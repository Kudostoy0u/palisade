//! Region `grove`: what the harvest did to Copperleaf and Glasswort, and the fields and shores between them. It lies ON TOP of the places of `inland.rs` and takes nothing away. World metres.
//! The three things a player tells about: the yard of presses with two legs in the leaves, and the heap as high as a house beside the inn; the glasshouse that grew 40 m out of its house, up to a gourd that broke the scale; the lame trailer at the old field.
use crate::out::Info;
use crate::plan::*;
use pal_core::math::Rng;
use pal_core::*;
use std::f32::consts::PI;

/// The old version of this layer: nothing.
pub fn region(_: &mut Plan, _: u64) {}
pub fn region_new(p: &mut Plan, seed: u64) {
    let mut s = Site { p, c: Vec2::ZERO, y: 0.0, rng: Rng::new(seed ^ 0x6702e), name: "Grove".into() };
    copperleaf(&mut s); between(&mut s); glasswort(&mut s); shores(&mut s);
}
/// Harvest, surface and solidity of `grove/...` (name without the prefix).
pub fn info(name: &str) -> Option<Info> {
    use Resource::*; use Surface as F; let i = |res, hp, yield_, surface| Some(Info { harvest: Some(Harvest { res, hp, yield_ }), surface, solid: true });
    match name { "burst_house" => i(Metal, 900.0, 120, F::Glass), "vine_tunnel" | "vine_tunnel_side" => i(Wood, 320.0, 40, F::Foliage), "prize_gourd" => i(Wood, 360.0, 50, F::Foliage), "barrel_wall" | "barrel_wall_straw" => i(Wood, 260.0, 40, F::Wood), "buried_joker" => i(Wood, 220.0, 24, F::Foliage),
        "cider_press" | "cider_press_straw" => i(Wood, 320.0, 50, F::Wood), "lame_trailer" => i(Wood, 340.0, 50, F::Wood), "field_wall" | "field_wall_green" => i(Brick, 260.0, 30, F::Rock), "cold_frames" => i(Brick, 260.0, 34, F::Brick), "long_house" => i(Brick, 900.0, 90, F::Brick), "roof_pane" => i(Metal, 20.0, 2, F::Glass), "leaf_heap" => Some(Info { harvest: None, surface: F::Foliage, solid: false }), _ => None }
}

/// Middle and floor of the long glasshouse, 44 m along X; its roof is `PANES` objects `grove/roof_pane` in one row, 1.1 m apart.
pub const LONG: (f32, f32) = (726.0, 369.4);
const LONG_Y: f32 = 7.85;
pub const PANES: usize = 40;
/// Origin of the leaf heap: 6 m to each side, 10 m out from its crest (z + 1), 4.9 m high; the inn's front (z = 405) cuts off its south side.
pub const HEAP: (f32, f32) = (379.55, 402.4);

/// (mesh, x, z, where its front looks)
type Thing = (&'static str, f32, f32, f32);
/// Mesh of a thing at this place. Copper leaves lie only where copper trees shed them, in and around Copperleaf; at Glasswort, on the old field and on the shores the same things stand in straw and weeds.
fn here(m: &str, x: f32, z: f32) -> String { let bare = x > 470.0 || z < 250.0; format!("grove/{m}{}", match m { "barrel_wall" | "cider_press" if bare => "_straw", "field_wall" if bare => "_green", _ => "" }) }
fn set(s: &mut Site, v: &[Thing]) { for (m, x, z, yaw) in v { s.put(&here(m, *x, *z), *x, *z, *yaw, Y::Span, 1.0, WHITE) } }
/// Corner of an old field wall; `dx` and `dz` say which way its arms run. One to three panels along X, one or two along Z, sometimes with a gap; a stone or two where it broke off.
fn corner(s: &mut Site, x: f32, z: f32, dx: f32, dz: f32) {
    let k = (x * 3.0 + z * 7.0) as i32; let (a, b): (&[f32], &[f32]) = match k.rem_euclid(4) { 0 => (&[0., 1.], &[0.]), 1 => (&[0., 2.], &[0.]), 2 => (&[0.], &[0., 1.]), _ => (&[0., 1.], &[0., 1.4]) };
    for (i, q) in a.iter().enumerate() { s.put(&here("field_wall", x, z), x + dx * (2.5 + 5.0 * q), z, if (k + i as i32) % 2 == 0 { N } else { S }, Y::Span, 1.0, WHITE) } for (i, q) in b.iter().enumerate() { s.put(&here("field_wall", x, z), x, z + dz * (2.7 + 5.0 * q), if (k + i as i32) % 2 == 0 { W } else { E }, Y::Span, 1.0, WHITE) }
    s.put("nature/rubble_a", x + dx * (5.6 + 5.0 * a[a.len() - 1]), z + dz * 0.3, x, Y::Ground, 0.7, WHITE); }
/// What is left of one side of an old field, from `a` towards `b`: runs of 5 m panels, (metres from `a`, panels, how deep the run has sunk). All runs of a side lie on one line, so that they point at each other.
fn side(s: &mut Site, a: (f32, f32), b: (f32, f32), runs: &[(f32, i32, f32)]) {
    let (a, b) = (vec2(a.0, a.1), vec2(b.0, b.1)); let d = (b - a).normalize_or(Vec2::X); let yaw = (-d.y).atan2(d.x);
    for (from, n, deep) in runs { for i in 0..*n { let p = a + d * (from + 2.5 + i as f32 * 4.96); s.put(&here("field_wall", p.x, p.y), p.x, p.y, if i % 2 == 0 { yaw } else { yaw + PI }, if *deep > 0.0 { Y::Up(-deep - 0.06 * i as f32) } else { Y::Span }, 1.0, WHITE) }
        for e in [from - 0.5, from + *n as f32 * 4.96 + 0.6] { let p = a + d * e + vec2(-d.y, d.x) * 0.25; s.put("nature/rubble_a", p.x, p.y, e, Y::Ground, 0.62, WHITE) } } }
fn maple(s: &mut Site, x: f32, z: f32, k: f32) { s.put("nature/maple_b", x, z, x * 1.7 + z, Y::Ground, k, [255, 206, 178]) }

/// The harvest that turned everything red: barrels, presses and raked copper leaves; the square is the yard.
fn copperleaf(s: &mut Site) {
    s.p.looks.push(Look { lo: vec2(300., 318.), hi: vec2(432., 428.), fade: 22.0, tint: [1.16, 0.95, 0.80], grass: 0.8 });
    set(s, &[("cider_press", 342., 367., E), ("barrel_wall", 366., 356.2, N), ("buried_joker", 381.5, 370.5, W)]); s.tint("tractor", 364., 385.5, E, mesh::rgb(0xC8563A)); s.loot(LootKind::Floor, 345.4, 369.4, 0.3);
    set(s, &[("barrel_wall", 356.6, 319., E), ("cold_frames", 350.5, 384.5, S), ("lame_trailer", 380., 384.5, 0.4), ("cold_frames", 331.5, 353.6, 1.07), ("lame_trailer", 376., 316., W), ("barrel_wall", 399.2, 351.2, -1.07), ("barrel_wall", 390.5, 368., E), ("barrel_wall", 326.5, 346., E), ("cider_press", 402., 389., W), ("cold_frames", 325., 393., E), ("barrel_wall", 352., 432., S), ("cold_frames", 375., 430., S), ("barrel_wall", 396., 421., W),
        ("cider_press", 306., 322., E), ("barrel_wall", 322., 332., S), ("barrel_wall", 432., 322., W), ("cold_frames", 438., 338., E), ("barrel_wall", 442.4, 401., W), ("cold_frames", 428., 432., N), ("barrel_wall", 396., 459., N), ("barrel_wall", 294., 406., E), ("lame_trailer", 296., 324., N),
        ("barrel_wall", 362., 296.5, N), ("cold_frames", 322., 313., N), ("barrel_wall", 288., 337., E), ("cold_frames", 414., 331., S), ("barrel_wall", 395., 404., W), ("cider_press", 408., 431., N), ("cold_frames", 292., 424., E)]);
    for (x, z, a, b) in [(338., 306., 1., 1.), (392., 312., -1., 1.), (292., 361., -1., -1.), (291., 379., -1., 1.), (441., 361., 1., -1.), (441., 379., 1., 1.), (399., 446., -1., -1.), (330., 444., 1., -1.), (318., 412., 1., 1.), (418., 416., -1., 1.), (448., 412., -1., 1.), (444., 330., -1., -1.), (290., 402., -1., 1.), (440., 441., -1., -1.)] { corner(s, x, z, a, b) }
    // two weeks of leaves against the front of the inn, between its door and the corner; its roof has a stair: a soft fall (World systems)
    s.put("grove/leaf_heap", HEAP.0, HEAP.1, N, Y::Span, 1.0, WHITE); // Span: it leans on the wall, so the circle that `dress` tests for things on `Ground` would reach into the inn
    for (x, z, k) in [(358.5, 332., 1.2), (371.5, 338., 1.05), (336., 380., 1.25), (396., 382., 1.15), (322., 361., 1.1), (408., 362., 1.0), (366., 432., 1.2), (300., 376.5, 1.1), (430., 377., 1.15), (346., 296., 1.2), (384., 300., 1.1)] { maple(s, x, z, k) }
}
/// Along the co-op road: a trailer that lost a wheel, an old walled field with cold frames.
fn between(s: &mut Site) {
    set(s, &[("lame_trailer", 552.8, 399.6, PI - 0.437), ("cold_frames", 556., 436., N), ("cold_frames", 577., 447., W), ("barrel_wall", 480., 372.5, 2.86), ("barrel_wall", 537., 434., -0.3), ("barrel_wall", 500., 378., 2.86)]); s.loot(LootKind::Floor, 556., 433.6, 0.0);
    // one field of 70 x 48 m: its north side with the gate follows the road, the west side goes under, half of the south side is gone
    let (nw, ne, se, sw) = ((528., 417.), (597., 438.), (592., 467.), (532., 465.)); side(s, nw, ne, &[(0.0, 4, 0.0), (24.2, 1, 0.0), (56.5, 3, 0.0)]); side(s, nw, sw, &[(0.6, 2, 0.0), (11.5, 2, 0.5)]); side(s, sw, se, &[(3.0, 1, 0.55), (12.0, 2, 0.0), (34.0, 1, 0.0), (47.0, 2, 0.3)]); /* the track goes through between the second and the third */ side(s, se, ne, &[(0.6, 3, 0.0)]);
    let d = vec2(69., 21.).normalize_or(Vec2::X); let p = vec2(528., 417.) + d * 22.0; s.put("field_gate_wide_open", p.x, p.y, (-d.y).atan2(d.x), Y::Ground, 1.0, WHITE);
}
/// The glasshouse that grew out of its house. The vine runs 40 m over the field and ends at the prize.
fn glasswort(s: &mut Site) {
    let house = vec2(670., 361.); let mut a = 3.34f32; let dir = |a: f32| vec2(a.cos(), a.sin()); // angle in the ground plane: x east, z south
    s.pad_y(house.x, house.y, 8.5, 8.0, 14., 8.4); s.put("grove/burst_house", house.x, house.y, -a, Y::Ground, 1.0, WHITE);
    let mut at = house + dir(a) * 6.9; let mut way = vec![vec2(690., 374.), house - dir(a) * 9.0, house - dir(a) * 6.4]; way.push(at);
    for (i, turn) in [0.0f32, 0.12, 0.16, 0.16, 0.08, -0.08, -0.16, -0.14].into_iter().enumerate() { a += turn; let c = at + dir(a) * 2.42; at += dir(a) * 4.84; way.push(at); let side = i == 2 || i == 5; let yaw = -a + if i == 5 { PI } else { 0.0 };
        s.put(if side { "grove/vine_tunnel_side" } else { "grove/vine_tunnel" }, c.x, c.y, yaw, Y::Span, 1.0, WHITE); if i == 4 { s.loot(LootKind::Floor, c.x, c.y, 0.4) } }
    let end = at + dir(a) * 5.6; s.put("grove/prize_gourd", end.x, end.y, -a + 0.5 * PI + 0.35, Y::Ground, 1.0, WHITE); let q = end + dir(a) * 3.2; s.loot(LootKind::Chest, q.x, q.y, -a - 0.5 * PI); let q = house + dir(3.34) * 1.2; s.loot(LootKind::Floor, q.x, q.y, 0.2);
    s.p.paths.push(Road { pts: way, half: 1.1, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "vine way".into() });
    set(s, &[("cold_frames", 634., 398., W), ("cold_frames", 706., 352., N), ("cold_frames", 634., 414., E), ("barrel_wall", 652., 338., N), ("cold_frames", 621., 326., W), ("barrel_wall", 630., 370., W),
        // between the glass rows and inside the hedge
        ("cold_frames", 655., 378.8, S), ("cold_frames", 656., 423., S), ("cold_frames", 684., 423., S), ("barrel_wall", 752.5, 383., W), ("barrel_wall", 655., 369., S), ("lame_trailer", 794., 369., 0.2), ("barrel_wall", 801., 426., N), ("cold_frames", 763.2, 396., E), ("cold_frames", 763.2, 411., E), ("cider_press", 709., 386., W), ("barrel_wall", 707., 405., E), ("barrel_wall", 651., 441.5, N), ("cold_frames", 646., 466., W), ("barrel_wall", 664., 479., S), ("barrel_wall", 754., 474., W), ("barrel_wall", 728., 500., W), ("barrel_wall", 730., 341., S), ("cold_frames", 812., 353., S), ("lame_trailer", 757., 311., S)]);
    for (x, z, a, b) in [(600., 352., 1., -1.), (604., 398., 1., -1.), (650., 312., -1., 1.), (616., 380., -1., -1.), (682., 508., -1., 1.), (804., 496., -1., 1.), (622., 508., 1., -1.)] { corner(s, x, z, a, b) }
    // the long glasshouse on the shoulder above the shore field: four pieces in line, forty panes on them in one row from west to east
    s.pad_y(LONG.0, LONG.1, 23.0, 3.4, 9.0, LONG_Y); for i in 0..4 { s.put("grove/long_house", LONG.0 - 16.5 + 11.0 * i as f32, LONG.1, N, Y::Abs(LONG_Y), 1.0, WHITE) }
    for i in 0..PANES { s.put("grove/roof_pane", LONG.0 - 21.45 + 1.1 * i as f32, LONG.1 - 0.045, N, Y::Abs(LONG_Y + 3.03), 1.0, WHITE) } s.loot(LootKind::Floor, LONG.0 - 12.0, LONG.1 - 0.4, 0.0); s.loot(LootKind::Chest, LONG.0 + 19.5, LONG.1 + 0.2, W);
    // round the gravel ground at (785, 400), which stays open: 40 x 30 m
    set(s, &[("cold_frames", 784., 381., N), ("barrel_wall", 811., 401., W), ("lame_trailer", 786., 422., N), ("barrel_wall", 826., 424., W), ("cold_frames", 770., 446., E)]); for (x, z, a, b) in [(824., 372., -1., 1.), (806., 448., -1., -1.), (770., 470., 1., -1.)] { corner(s, x, z, a, b) }
}
/// Barrels wait on both shores for a boat that brings empty ones back.
fn shores(s: &mut Site) {
    set(s, &[("barrel_wall", 522., 296., N), ("barrel_wall", 588., 296., N), ("barrel_wall", 682., 300., N), ("barrel_wall", 774., 268., N), ("lame_trailer", 716., 298., N), ("lame_trailer", 566., 284., N), ("barrel_wall", 428., 184., E), ("barrel_wall", 372., 200., S), ("lame_trailer", 428., 238., E)]);
    for (x, z, a, b) in [(550., 306., 1., -1.), (616., 306., 1., -1.), (742., 288., 1., -1.), (430., 212., 1., -1.), (806., 250., -1., -1.), (352., 190., 1., 1.), (494., 286., 1., -1.), (528., 326., 1., 1.), (610., 285., 1., 1.), (680., 282., -1., 1.), (366., 164., -1., 1.)] { corner(s, x, z, a, b) }
}
