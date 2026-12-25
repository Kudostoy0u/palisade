//! Region `east`: Meridian, Cape Light and the lagoon. Area (x; z): 540..1000; -600..-200 and the ring around the lagoon to z 330. Plan: docs/REGIONS.md. This file belongs to the region's designer.
use super::{AMBER, CREAM, TEAL};
use crate::building::{Bld, Roof, Use};
use crate::out::Info;
use crate::plan::*;
use pal_core::*;
use std::f32::consts::PI;

/// Everything this region puts on the island. The Island director switches it to `region_new`.
pub fn region(p: &mut Plan, seed: u64) {
    super::upland::meridian(p, seed);
    super::coast::cape_light(p, seed);
}
/// First step of the rebuilt region: the freighter and Petal Beach beside the old Meridian and the old Cape Light.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) {
    super::upland::meridian(p, seed);
    super::coast::cape_light(p, seed);
    wreck(p, seed);
    arm(p, seed);
}
/// Second step, in work: the great dish in the place of the old Meridian. Not to be used before the hill around it is as full as the old one.
#[allow(dead_code)]
pub fn region_next(p: &mut Plan, seed: u64) {
    dish(p, seed);
    hill(p, seed);
    super::coast::cape_light(p, seed);
    cape(p, seed);
    wreck(p, seed);
    arm(p, seed);
    halts(p, seed);
    bathers(p, seed);
    // two stretches the count of 02:31 still found too long: the foot of the east cliff (66 m) and the road past the surveyors' camp (62 m), where the post van brings them their letters
    let mut s = Site::new(p, "Meridian Array", 725.0, -385.0, 31.9, 70.0, false, seed); let c = s.c;
    for (m, x, z, yaw, y, tint) in [("east/clint_a", 851.6f32, -377.0f32, 0.35f32, Y::Ground, WHITE), ("boat_small", 853.0, -370.6, 1.25, Y::Tilt, TEAL_RGB), ("east/tideline", 853.6, -382.0, 1.2, Y::Ground, WHITE),
        ("van", 706.0, -236.0, 0.36, Y::Tilt, MUSTARD_RGB), ("traffic_cone", 704.2, -231.6, 0.0, Y::Ground, WHITE), ("crate_wood", 708.4, -234.6, 0.5, Y::Ground, WHITE)] { s.put(m, x - c.x, z - c.y, yaw, y, 1.0, tint) }
}
/// Two bathing spots on the arm. The large one lies on the lagoon side with the bow of the ship in full view; whoever was here ran off to look at it. World metres.
fn bathers(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Petal Beach", 840.0, 90.0, 3.7, 70.0, false, seed); let c = s.c;
    let mut set = |v: &[(&str, f32, f32, f32, [u8; 3])]| for (m, x, z, yaw, tint) in v { s.put(m, x - c.x, z - c.y, *yaw, if *m == "towel" { Y::Tilt } else { Y::Ground }, 1.0, *tint) };
    set(&[("parasol", 792.8, 55.9, 0.15, CORAL_RGB), ("towel", 791.7, 57.6, 0.2, TEAL_RGB), ("towel", 793.1, 58.0, 0.05, MUSTARD_RGB), ("living/cool_box", 794.6, 57.2, 0.5, WHITE), ("windbreak", 795.6, 54.6, 0.4, MUSTARD_RGB),
        ("parasol", 797.2, 62.6, -0.2, TEAL_RGB), ("towel", 795.8, 63.8, 0.7, CORAL_RGB), ("beach_ball", 798.6, 60.0, 0.4, CORAL_RGB), ("lookout_chair", 786.8, 54.6, W, WHITE),
        // the castle, its builder's spade still upright in the sand, and the next heap already dug
        ("sand_castle", 788.4, 64.0, 0.3, WHITE), ("sand_heap", 790.4, 64.9, 0.8, WHITE), ("spade", 787.1, 65.0, 0.6, CORAL_RGB), ("bucket", 788.9, 65.9, 0.0, MUSTARD_RGB), ("bucket", 786.9, 63.0, 1.1, TEAL_RGB),
        // a kick-about with two cones for a goal and a limestone block behind it, so that nobody has to run after the ball
        ("east/clint_a", 793.6, 74.6, 0.45, WHITE), ("traffic_cone", 790.9, 71.6, 0.0, WHITE), ("traffic_cone", 794.1, 71.2, 0.9, WHITE), ("football", 791.4, 67.4, 0.0, WHITE)]);
    set(&[("parasol", 829.4, 124.6, 0.1, MUSTARD_RGB), ("towel", 828.2, 122.8, 0.3, CORAL_RGB), ("towel", 829.8, 122.5, 0.15, TEAL_RGB), ("sand_castle", 824.6, 121.4, 1.0, WHITE), ("spade", 825.7, 120.1, 0.4, TEAL_RGB), ("bucket", 823.2, 120.6, 0.0, CORAL_RGB), ("football", 829.9, 117.6, 0.0, WHITE)]);
}
/// Halts on the five open stretches of the east (78 to 114 m without anything to stand behind, measured with cover_gaps): each a small place of its own, something to look at, to search and to hide behind.
/// World metres. The listening lane (724, -339) to (797, -112) stays free, 9 m to both sides.
fn halts(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Meridian Array", 725.0, -385.0, 31.9, 70.0, false, seed); let c = s.c;
    let mut set = |v: &[(&str, f32, f32, f32, Y, [u8; 3])]| for (m, x, z, yaw, y, tint) in v { s.put(m, x - c.x, z - c.y, *yaw, *y, 1.0, *tint) };
    let g = Y::Ground; let w = WHITE;
    // west foot of the hill: the pitch of those who cut the lane, their logs stacked and never fetched, limestone ribs above and below it
    set(&[("log_pile", 573.0, -285.0, 0.35, g, w), ("log_pile", 577.6, -281.4, 1.75, g, w), ("crate_stack", 571.4, -279.8, 0.5, g, w), ("hand_cart", 576.2, -288.6, 2.2, g, w), ("nature/stump_a", 569.0, -289.4, 0.0, g, w),
        ("east/clint_a", 566.0, -312.0, 1.2, g, w), ("east/clint_b", 571.4, -308.2, 0.3, g, w), ("east/agave", 568.6, -308.6, 0.7, g, w), ("east/clint_b", 575.0, -255.0, 2.0, g, w), ("east/clint_a", 580.6, -258.6, 0.5, g, w), ("east/clint_c", 573.4, -250.6, 1.1, g, w), ("east/clint_b", 552.0, -276.0, 1.3, g, w), ("east/clint_a", 556.4, -272.2, 2.9, g, w), ("east/clint_a", 593.0, -291.0, 0.9, g, w), ("east/clint_b", 588.4, -294.6, 2.4, g, w)]);
    // the south slope: ribs that follow the hill, and between them the surveyors' camp, its owner out for a walk
    set(&[("east/clint_a", 668.0, -259.0, 0.2, g, w), ("east/clint_b", 673.4, -255.4, 1.4, g, w), ("east/agave", 670.6, -256.0, 2.0, g, w),
        ("tent", 688.0, -264.0, 0.7, g, MUSTARD_RGB), ("crate_stack", 692.6, -266.6, 0.2, g, w), ("campfire", 687.4, -259.4, 0.0, g, w), ("crate_wood", 684.8, -260.2, 0.9, g, w), ("chair", 689.8, -259.0, 2.6, g, w), ("barrel", 691.8, -268.8, 0.0, g, w),
        ("east/clint_b", 730.0, -238.0, 0.6, g, w), ("east/clint_a", 734.8, -242.0, 2.2, g, w), ("east/clint_c", 727.0, -243.4, 1.9, g, w), ("east/agave", 731.4, -241.4, 1.0, g, w)]);
    // above the town: a last pair of ribs, and a cart that lost its load on the way down from the camp
    set(&[("east/clint_b", 660.0, -221.0, 0.4, g, w), ("east/clint_a", 655.2, -217.4, 1.9, g, w), ("east/agave", 657.6, -221.6, 0.2, g, w), ("crate_stack", 628.0, -216.0, 0.7, g, w), ("hand_cart", 631.6, -219.0, 2.6, g, w), ("crate_wood", 626.0, -219.4, 0.2, g, w), ("east/clint_a", 621.6, -213.8, 1.1, g, w)]);
    // the meadow above the north cliff: a bench that looks out to sea in the lee of two ribs
    set(&[("east/clint_a", 788.0, -546.0, 2.5, g, w), ("east/clint_b", 793.2, -540.6, 0.9, g, w), ("bench", 791.0, -544.6, 5.6, g, w), ("east/agave", 786.4, -541.6, 0.4, g, w), ("milk_churns", 794.8, -544.0, 0.0, g, w)]);
    // cargo of the freighter that the sea has carried ashore: north shore of the lagoon, and the south arm
    set(&[("container_open", 744.0, -98.0, 2.1, Y::Tilt, CORAL_RGB), ("crate_stack", 748.8, -102.6, 0.8, g, w), ("barrel", 740.2, -93.4, 0.0, g, w), ("crate_wood", 739.0, -95.4, 1.2, g, w), ("east/tideline", 742.0, -89.6, 1.3, g, w),
        ("shipping_container", 811.0, 158.0, 0.5, Y::Up(-0.55), TEAL_RGB), ("crate_stack", 815.6, 154.0, 1.9, g, w), ("crate_wood", 807.4, 162.4, 0.4, g, w), ("container_open", 812.0, 196.0, 2.7, Y::Tilt, CORAL_RGB), ("crate_stack", 807.0, 200.6, 0.3, g, w), ("barrel", 816.2, 200.0, 0.0, g, w)]);
    for (kind, x, z, yaw) in [(LootKind::AmmoBox, 574.6f32, -282.6f32, 0.4f32), (LootKind::Floor, 690.0, -261.6, 0.0), (LootKind::Floor, 744.0, -98.0, 2.1), (LootKind::AmmoBox, 812.0, 196.0, 2.7)] { s.loot(kind, x - c.x, z - c.y, yaw) }
}
const MUSTARD_RGB: [u8; 3] = [0xE2, 0xB2, 0x4A]; const CORAL_RGB: [u8; 3] = [0xE0, 0x7A, 0x5F]; const TEAL_RGB: [u8; 3] = [0x3F, 0x9C, 0x98];
/// The great dish. Base and head share one spot and one yaw; the bowl points at the knock room of the freighter (compass 165.9).
const DISH_YAW: f32 = 3.38815;
fn dish(p: &mut Plan, seed: u64) {
    p.claim("east", vec2(700.0, -412.0), vec2(752.0, -358.0), false); p.claim("east", vec2(752.0, -398.0), vec2(794.0, -386.0), false);
    let mut s = Site::new(p, "Meridian Array", 725.0, -385.0, 31.9, 70.0, true, seed); s.pad_y(0.0, 0.0, 22.0, 22.0, 8.0, 32.0);
    cut(s.p);
    for m in ["east/dish_base", "east/drum"] { s.put(m, 0.0, 0.0, DISH_YAW, Y::Abs(31.9), 1.0, WHITE) }
    // the vault: the second lamp of the lighthouse waits here, packed for the ship that never sailed; two lockers; the desk of whoever kept count
    let at = |x: f32, z: f32| { let q = Quat::from_rotation_y(DISH_YAW) * vec3(x, 0.0, z); (q.x, q.z) }; for (m, x, z, yaw) in [("desk", 4.6f32, -5.2f32, 0.7f32), ("chair", 3.9, -4.1, 3.6), ("bookshelf", 7.4, -1.6, -1.5), ("shelf_store", -5.4, 4.6, 2.3), ("crate_stack", -5.6, -4.4, 0.9), ("crate_wood", -1.5, -7.75, 0.19), ("floor_lamp", 5.8, -4.4, 0.0), ("crate_wood", 5.6, 4.9, 0.8)] { let (a, b) = at(x, z); s.put(m, a, b, yaw + DISH_YAW, Y::Abs(32.04), 1.0, WHITE) }
    for (k, x, z, yaw) in [(LootKind::Chest, 3.4f32, 6.2f32, 0.0f32), (LootKind::Floor, -3.0, 6.6, 0.0)] { let (a, b) = at(x, z); let q = s.w(a, b); s.p.loot.push(LootAt { p: q, kind: k, yaw: yaw + DISH_YAW, y: Some(32.04) }) }
    // the best locker of the region stands in the drum: three steps from its door when somebody has turned the dish, else through the service door, across the vault, up the stair and round the railing
    { let (a, b) = at(-3.1, 1.3); let q = s.w(a, b); s.p.loot.push(LootAt { p: q, kind: LootKind::Bonded, yaw: DISH_YAW - PI * 0.5, y: Some(36.14) }) }
    let q = s.w(20.2, -3.0); s.p.loot.push(LootAt { p: q, kind: LootKind::Floor, yaw: W, y: Some(28.6) });
}
/// Middle of the empty ring, world (x, z).
const RING: Vec2 = vec2(672.0, -415.0);
/// Around the dish: the road, the empty ring with the island in it, a hark shell that listens to the freighter, hearing hall, crew house, workshop. World coordinates throughout.
fn hill(p: &mut Plan, seed: u64) {
    p.claim("east", vec2(655.0, -432.0), vec2(689.0, -398.0), false); p.claim("east", vec2(704.0, -350.0), vec2(748.0, -334.0), false);
    // the lane: whoever listened here cut the wood open towards the ship, wider with every step, so that shell, posts and freighter stand in one line
    for i in 0..24 { let t = i as f32 / 23.0; let q = vec2(724.0, -339.0).lerp(vec2(797.0, -112.0), t); let h = vec2(5.5 + 3.5 * t, 6.0); p.claim("east", q - h, q + h, false) }
    // and shaved the crest at z -205, up to 4 m, down to the line of sight from the slit to the ship's rail
    for i in 0..8 { let z = -229.0 + 6.0 * i as f32; let t = (z + 342.0) / 255.0; p.pads.push(Pad { c: vec2(723.0 + 77.0 * t, z), half: vec2(7.0, 3.2), y: 33.0 - 22.1 * t, blend: 14.0 }) }
    p.looks.push(Look { lo: RING - 13.0, hi: RING + 13.0, fade: 2.0, tint: [1.0, 1.0, 1.0], grass: 0.0 });
    // round the mown ring the grass stands long; the ways people really take are worn through it
    for (lo, hi) in [(vec2(640.0, -438.0), vec2(655.0, -388.0)), (vec2(656.0, -440.0), vec2(686.0, -432.0)), (vec2(656.0, -398.0), vec2(688.0, -386.0))] { p.looks.push(Look { lo, hi, fade: 5.0, tint: [1.04, 1.0, 0.9], grass: 2.8 }) }
    for way in [&[(690.5f32, -415.0f32), (686.0, -415.0)][..], &[(672.0, -429.5), (670.0, -437.0), (667.0, -444.5)], &[(657.5, -415.0), (651.0, -405.0), (652.5, -390.0), (657.5, -374.0)], &[(672.0, -400.5), (676.0, -390.0), (690.0, -379.0)], &[(696.0, -350.0), (708.0, -345.0), (720.0, -342.0), (732.0, -343.5)]] { for w in way.windows(2) { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let n = a.distance(b).ceil() as i32; for i in 0..=n { let q = a.lerp(b, i as f32 / n as f32); let h = 0.62 + 0.2 * math::hash2(q.x as i32, q.y as i32, 19); p.paves.push(Pave { lo: q - h, hi: q + h, cover: Cover::Dirt }) } } }
    let mut s = Site::new(p, "Meridian Array", 725.0, -385.0, 31.9, 70.0, false, seed); let c = s.c; let w = |x: f32, z: f32| (x - c.x, z - c.y);
    let (x, z) = w(RING.x, RING.y); s.pad_y(x, z, 16.0, 16.0, 9.0, 30.5); for i in 0..12 { let a = i as f32 * PI / 6.0 + PI / 12.0; let q = vec2(-a.sin(), -a.cos()) * 14.0; s.put("east/ring_seat", x + q.x, z + q.y, a, Y::Abs(30.4), 1.0, WHITE) } s.put("east/ring_map", x, z, 0.0, Y::Abs(30.4), 1.0, WHITE);
    // somebody has begun to bring the petals home: one of 24, on its sledge at the north gap
    s.put("east/petal_sledge", x + 1.5, z - 18.5, 0.2, Y::Ground, 1.0, WHITE);
    // the way across the hill, clear of the dish; gravel from it to every door and into the ring
    let v: Vec<_> = [(690.0f32, -455.0f32), (693.0, -436.0), (693.6, -412.0), (692.0, -386.0), (695.0, -362.0), (700.0, -345.0)].iter().map(|q| w(q.0, q.1)).collect(); s.street(&v, 3.3, Cover::Asphalt);
    for (x0, z0, x1, z1) in [(686.0f32, -416.2f32, 691.0f32, -413.8f32), (695.0, -414.5, 712.0, -411.5), (718.0, -430.0, 722.0, -410.0), (657.0, -369.0, 692.0, -366.4), (672.0, -445.0, 691.0, -440.5), (697.0, -388.0, 704.0, -384.0)] { let (a, b) = (w(x0, z0), w(x1, z1)); s.pave(a.0, a.1, b.0, b.1, Cover::Gravel) }
    for (x, z, hx, hz, b, y) in [(720.0f32, -437.5f32, 12.0f32, 9.5f32, 9.0f32, 32.0f32), (650.0, -367.5, 7.0, 9.5, 8.0, 36.0), (665.0, -450.0, 12.0, 7.0, 8.0, 32.0)] { let q = w(x, z); s.pad_y(q.0, q.1, hx, hz, b, y) }
    let q = w(720.0, -437.5); s.bld(q.0, q.1, 2, Bld::new("modern", Use::Lab, 4, 3, 2, Roof::Flat).hall(1).tint(0xF0DCC4).accent(TEAL).bare());
    let q = w(650.0, -367.5); s.bld(q.0, q.1, 3, Bld::new("suburb", Use::House, 3, 2, 2, Roof::Gable).tint(CREAM).porch().bare().lined());
    let q = w(665.0, -450.0); s.bld(q.0, q.1, 2, Bld::new("industrial", Use::Garage, 4, 2, 1, Roof::Flat).accent(AMBER).bare());
    rooms(&mut s);
    for (x, z) in [(724.0f32, -339.0f32)] { let q = w(x, z); s.put("east/hark", q.0, q.1, (x - 800.0).atan2(z + 87.5), Y::Up(-0.1), 1.0, WHITE) }
    let q = w(742.0, -436.0); s.prop("radio_mast", q.0, q.1, 0.6);
    // four listening posts march from the dish towards the ship, each a little smaller than the one before
    for i in 0..4 { let d = 27.0 + 5.5 * i as f32; let q = w(725.0 + 0.244 * d, -385.0 + 0.97 * d); s.put("antenna_dish", q.0, q.1, DISH_YAW + PI, Y::Ground, 1.5 - 0.22 * i as f32, WHITE) }
    // limestone for cover, agave at its feet; what the keepers of the ring left standing when they were called to the beach
    for (m, x, z, yaw, k) in [("east/clint_a", 645.0f32, -398.0f32, 0.6f32, 1.0f32), ("east/clint_c", 652.0, -425.0, 2.1, 1.0), ("east/clint_b", 681.0, -392.0, 0.3, 1.0), ("east/clint_a", 701.0, -428.0, 1.4, 1.0), ("east/clint_c", 704.0, -352.0, 0.4, 1.0), ("east/clint_b", 716.0, -349.0, 2.4, 1.0), ("east/clint_a", 746.0, -349.0, 1.0, 1.0), ("east/clint_c", 757.0, -372.0, 0.2, 1.0), ("east/clint_a", 759.0, -412.0, 2.7, 1.1), ("east/clint_b", 738.0, -416.0, 0.9, 1.0), ("east/clint_c", 680.0, -365.0, 1.8, 1.0), ("east/clint_b", 668.0, -355.0, 0.7, 1.0),
        ("east/agave", 647.2, -396.6, 0.0, 1.1), ("east/agave", 654.0, -426.4, 1.0, 0.9), ("east/agave", 683.0, -393.4, 2.0, 1.0), ("east/agave", 703.2, -427.0, 3.0, 1.2), ("east/agave", 702.4, -350.4, 4.0, 0.9), ("east/agave", 748.2, -350.4, 5.0, 1.1), ("east/agave", 758.6, -374.0, 0.5, 1.0), ("east/agave", 740.0, -417.0, 1.5, 0.9), ("east/agave", 660.0, -432.6, 2.5, 1.0), ("east/agave", 685.0, -399.0, 3.5, 0.8), ("nature/palm_a", 700.5, -431.0, 0.4, 1.0), ("nature/palm_b", 736.0, -429.0, 2.2, 0.95), ("nature/palm_a", 662.0, -360.0, 3.1, 1.0), ("nature/palm_b", 748.0, -414.5, 4.4, 1.05), ("nature/palm_a", 682.0, -436.5, 5.2, 0.9),
        ("hand_cart", 669.6, -432.8, 0.9, 1.0), ("wheelbarrow_loaded", 675.6, -435.0, 2.4, 1.0), ("crate_wood", 677.6, -433.4, 0.3, 0.9), ("bench", 700.4, -407.0, W, 1.0), ("bench", 740.5, -339.0, S, 1.0), ("picnic_table", 661.5, -381.0, 0.4, 1.0), ("washing_line", 644.0, -356.0, 1.3, 1.0), ("planter", 712.5, -429.0, 0.0, 1.0), ("planter", 727.5, -429.0, 0.0, 1.0), ("lamp_post", 697.8, -440.0, W, 1.0), ("lamp_post", 688.4, -402.0, E, 1.0), ("lamp_post", 698.0, -372.0, W, 1.0),
        ("van", 681.0, -443.0, W + 0.1, 1.0), ("car_pickup", 706.5, -436.0, N + 0.05, 1.0), ("bicycle", 658.2, -363.0, 0.4, 1.0), ("milestone", 688.6, -449.0, E, 1.0), ("sign_road", 698.6, -350.0, S, 1.0)] { let q = w(x, z); s.put(m, q.0, q.1, yaw, Y::Ground, k, WHITE) }
    for i in 0..6 { let q = w(645.5 + (i % 3) as f32 * 3.6, -462.0 + (i / 3) as f32 * 4.0); s.prop("solar_panel", q.0, q.1, 0.0) } for (x, z) in [(678.5f32, -452.0f32), (733.5, -444.0), (708.0, -414.0)] { let q = w(x, z); s.stores(q.0, q.1) }
    for (k, x, z, yaw) in [(LootKind::Floor, 672.0f32, -410.0f32, N), (LootKind::AmmoBox, 723.0, -336.5, N), (LootKind::Floor, 746.0, -346.0, W), (LootKind::Floor, 701.5, -409.0, E)] { let q = w(x, z); s.loot(k, q.0, q.1, yaw) }
}
/// What stands in the three houses of the hill; storeys 0 and 1. Doors, stairs and the way from each door to the next stay free.
fn rooms(s: &mut Site) { let c = s.c; let w = |x: f32, z: f32| (x - c.x, z - c.y); let (rx, rz) = (712.0f32, -433.6f32); let to = |x: f32, z: f32| (x - rx).atan2(z - rz);
    // hearing hall: the receiver by the west wall, and before it the evening's audience. Everybody brought a seat from home, no two alike
    for (m, x, z) in [("sofa", 715.4f32, -431.9f32), ("armchair", 715.6, -434.6), ("picnic_table", 716.4, -438.3), ("barrel", 717.6, -433.4), ("chair", 718.0, -435.3), ("bench", 719.6, -432.2), ("crate_wood", 719.7, -436.4), ("milk_churns", 721.4, -434.4), ("wheelbarrow", 722.6, -437.2)] { let q = w(x, z); s.put(m, q.0, q.1, to(x, z), Y::Floor(0), if m == "crate_wood" { 0.7 } else { 1.0 }, WHITE) }
    for (m, x, z, yaw, f) in [("tv_stand", rx, rz, E, 0), ("floor_lamp", 711.4, -431.6, 0.0, 0), ("rug", 713.9, -433.4, PI * 0.5, 0), ("shelf_store", 712.2, -443.9, S, 0), ("shelf_store", 714.7, -443.9, S, 0), ("shelf_store", 720.8, -443.9, S, 0), ("desk", 724.6, -443.9, S, 0), ("chair", 724.6, -442.8, N, 0), ("cabinet", 728.9, -432.2, W, 0),
        // on the loft: the watch that writes down what comes in
        ("table", 713.6, -442.4, 0.0, 1), ("chair", 712.9, -441.5, N, 1), ("chair", 714.4, -443.4, S, 1), ("sofa", 719.4, -443.6, S, 1), ("floor_lamp", 721.2, -443.9, 0.0, 1), ("crate_stack", 711.6, -444.0, S, 1), ("bookshelf", 710.7, -441.6, E, 1), ("barrel", 729.0, -444.0, 0.0, 1),
        // crew house: a meal for six, left standing
        ("table", 652.6, -363.0, 0.0, 0), ("chair", 651.2, -363.0, E, 0), ("chair", 654.0, -363.0, W, 0), ("chair", 652.1, -361.9, N, 0), ("chair", 653.2, -361.7, 0.5, 0), ("chair", 652.1, -364.1, S, 0), ("chair", 653.4, -364.5, 2.4, 0), ("sofa", 647.2, -360.9, N, 0), ("armchair", 646.0, -363.3, E, 0), ("rug", 647.6, -362.7, 0.0, 0), ("bookshelf", 650.36, -367.4, E, 0), ("fridge", 651.0, -374.3, S, 0), ("stove", 652.2, -374.3, S, 0), ("sink", 653.3, -374.4, S, 0), ("counter", 654.3, -372.6, W, 0),
        ("bathtub", 654.1, -373.0, W, 1), ("toilet", 651.5, -374.2, S, 1), ("sink", 652.7, -374.4, S, 1), ("bed", 653.5, -368.3, W, 1), ("cabinet", 650.44, -367.3, E, 1), ("rug", 651.9, -367.4, 0.1, 1), ("bed", 653.5, -361.5, W, 1), ("desk", 651.5, -360.7, N, 1), ("chair", 651.5, -361.8, S, 1), ("bookshelf", 646.1, -374.4, S, 1), ("armchair", 647.7, -373.5, S, 1), ("planter", 649.0, -360.8, N, 1),
        // workshop: one petal in for repair, its tools round it
        ("east/petal_side", 665.0, -453.3, 0.0, 0), ("table", 658.4, -453.9, S, 0), ("shelf_store", 655.9, -450.6, E, 0), ("hand_trolley", 669.6, -451.6, 0.7, 0), ("crate_stack", 670.8, -454.1, S, 0), ("hand_cart", 671.8, -447.6, 1.2, 0), ("rope_coil_heavy", 661.2, -451.0, 0.4, 0), ("barrel", 655.9, -448.3, 0.0, 0), ("wheelbarrow", 665.0, -448.6, 0.3, 0)] { let q = w(x, z); s.put(m, q.0, q.1, yaw, Y::Floor(f), 1.0, WHITE) }
    for (kind, x, z, y, yaw) in [(LootKind::Chest, 711.2f32, -441.6f32, 32.0f32, E), (LootKind::Floor, 716.8, -442.2, 36.0, S), (LootKind::Floor, 652.4, -371.6, 36.0, S), (LootKind::Chest, 648.4, -363.6, 40.0, W), (LootKind::Floor, 652.0, -371.8, 40.0, S), (LootKind::Chest, 673.8, -447.0, 32.0, W), (LootKind::AmmoBox, 658.6, -452.4, 32.0, S)] { s.p.loot.push(LootAt { p: vec2(x, z), kind, yaw, y: Some(y + 0.05) }) }
}
/// The bird hospital: a room cut into the step between two benches of the cape, its mouth to the lagoon (+Z), a stair up to the bench above, a window to the ledge on the east. The feathers lead along that ledge
/// to a locker and the widest view of the lagoon. The mesh `cave` is turned by half a circle: world = (CAVE.x - x, CAVE.z - z).
const CAVE: Vec3 = vec3(877.0, 5.35, -189.2);
fn cape(p: &mut Plan, seed: u64) {
    p.claim("east", vec2(863.0, -197.0), vec2(897.0, -178.0), false);
    { let mut s = Site::new(p, "Cape Light", 877.0, -186.0, 5.2, 24.0, false, seed);
        // the bench above, level round the cut; the bench below, level along the ledge
        let c = s.c; for (x, z, hx, hz, b, y) in [(875.0f32, -194.5f32, 11.0f32, 3.4f32, 4.0f32, 9.1f32), (868.0, -186.0, 3.9, 1.4, 3.0, 9.1), (881.0, -181.0, 13.0, 2.2, 4.0, 5.25), (889.0, -186.0, 5.5, 4.0, 3.0, 5.25)] { s.pad_y(x - c.x, z - c.y, hx, hz, b, y) } }
    for x in 866..=894 { for z in -190..=-183 { let (fx, fz) = (x as f32, z as f32); let y = if x > 881 { 5.25 } else if x >= 873 { 4.85 } else if z <= -188 { CAVE.y + 3.7 * ((CAVE.x - fx - 4.7) / 6.6).clamp(0.0, 1.0) - 0.8 } else { continue }; p.pads.push(Pad { c: vec2(fx, fz), half: Vec2::splat(0.3), y, blend: 0.0 }) } }
    let mut s = Site::new(p, "Cape Light", 877.0, -186.0, 5.2, 24.0, false, seed); let c = s.c; let w = |x: f32, z: f32| (x - c.x, z - c.y); // a site moves its middle to the building grid
    let q = w(CAVE.x, CAVE.z); s.put("east/cave", q.0, q.1, PI, Y::Abs(CAVE.y), 1.0, WHITE);
    for (m, x, z, yaw, k) in [("east/clint_a", 868.4f32, -181.6f32, 0.2f32, 1.0f32), ("east/clint_b", 886.6, -191.6, 1.3, 1.0), ("east/clint_c", 892.4, -190.6, 0.5, 1.1), ("east/clint_a", 895.6, -183.4, 1.7, 0.9), ("east/agave", 870.8, -180.2, 0.4, 1.0), ("east/agave", 889.4, -190.2, 2.0, 0.9), ("east/agave", 883.4, -181.0, 3.0, 0.8), ("bench", 890.6, -180.4, S, 1.0), ("crate_wood", 871.8, -182.0, 0.4, 0.9), ("barrel", 882.6, -189.2, 0.0, 1.0)] { let q = w(x, z); s.put(m, q.0, q.1, yaw, Y::Ground, k, WHITE) }
    for (m, x, z, yaw) in [("east/clint_c", 879.0f32, -188.6f32, 1.1f32), ("east/agave", 875.0, -187.0, 0.0), ("washing_line", 876.0, -185.2, W)] { let q = w(x, z); s.put(m, q.0, q.1, yaw, Y::Abs(CAVE.y + 3.68), 1.0, WHITE) }
    let q = w(893.2, -187.2); s.loot(LootKind::Chest, q.0, q.1, W); s.p.loot.push(LootAt { p: vec2(874.6, -185.4), kind: LootKind::Floor, yaw: S, y: Some(CAVE.y + 0.03) });
}
/// Ground taken away for the vault's stair, the recorders' room, the passage and the ledge in front of its door (same axes as `passage` in region_east.rs: metres from (725, -385), heights from 31.9).
fn cut(p: &mut Plan) { let mut v = vec![]; for i in 4..67 { for j in -15..3 { let (x, z) = (i as f32, j as f32); let q = Quat::from_rotation_y(-DISH_YAW) * vec3(x, 0.0, z); let (a, c) = (-q.x, q.z.abs());
        let y = if (13.0..=23.0).contains(&x) && (-11.0..=-1.0).contains(&z) { -3.75 } else if (23.0..62.0).contains(&x) && (-9.0..=-5.0).contains(&z) { low(x) - 0.45 } else if (35.0..=39.0).contains(&x) && (-14.0..-9.0).contains(&z) { math::lerp(-3.97, 0.0, (-8.6 - z) / 6.0) - 0.75 } else if x >= 62.0 && (-11.0..=-3.0).contains(&z) { -5.62 } else if (7.5..14.5).contains(&a) && c < 2.6 { (0.14 - (a - 8.5) * 0.688).clamp(-3.3, 0.0) - 0.9 } else { continue };
        v.push(((725 + i) % 4 == 0 && (-385 + j) % 4 == 0, Pad { c: vec2(725.0 + x, -385.0 + z), half: Vec2::splat(0.3), y: 31.9 + y, blend: 0.0 })) } } v.sort_by_key(|a| a.0); p.pads.extend(v.into_iter().map(|a| a.1)) }
/// Passage floor, as `low` in region_east.rs.
fn low(x: f32) -> f32 { let p = [(21.5f32, -3.3f32), (40.0, -4.1), (51.0, -5.0), (62.0, -5.6)]; for w in p.windows(2) { if x < w[1].0 { return math::lerp(w[0].1, w[1].1, ((x - w[0].0) / (w[1].0 - w[0].0)).max(0.0)) } } p[3].1 }
/// The freighter across the lagoon mouth. Ship coordinate s (0 stern .. 131 stem) lies at x = 800, z = s - 116; every part is placed by the middle of its stretch, at sea level.
fn wreck(p: &mut Plan, seed: u64) {
    p.claim("east", vec2(772.0, -134.0), vec2(830.0, 22.0), false);
    let mut s = Site::new(p, "The Broken Freighter", 800.0, -50.0, 0.0, 75.0, false, seed);
    // ground (x, z here are metres from (800, -50)): the bank for the gangway, sand at the stern door, the ford through the break, sand under the bow
    s.pad_y(-9.4, -76.5, 3.2, 3.2, 5.0, 6.4); s.pad_y(-14.0, -48.5, 5.0, 3.6, 6.0, 0.95); s.pad_y(0.0, -1.0, 22.0, 9.0, 9.0, -0.65); s.pad_y(17.5, 51.5, 8.0, 10.5, 7.0, 0.45);
    aground(s.p); for (x, z, yaw, k) in [(-12.6f32, 39.5f32, 1.3f32, 1.1f32), (-10.4, 49.0, 1.0, 0.9), (-5.4, 60.2, 0.4, 1.15), (2.6, 63.8, -0.5, 0.8), (9.8, 56.2, -1.1, 1.0)] { s.put("east/tideline", x, z, yaw, Y::Ground, k, WHITE) }
    for (m, at) in [("wreck_stern", 14.5f32), ("wreck_house", 16.0), ("wreck_aft", 43.5), ("wreck_mast", 65.0), ("wreck_plate", 65.0), ("wreck_fore", 86.5), ("wreck_bow", 116.0)] { s.put(&format!("east/{m}"), 0.0, at - 66.0, 0.0, Y::Abs(0.0), 1.0, WHITE) }
    for (m, at, y) in [("wreck_mess", 16.0f32, 7.9f32), ("wreck_spill", 43.5, 0.9)] { s.put(&format!("east/{m}"), 0.0, at - 66.0, 0.0, Y::Abs(y), 1.0, WHITE) }
    // never block the hold and the 'tween deck above each other where the main deck is open: the bots' long-range map then leaves the hold
    // furniture and cargo by deck: (mesh, x, s, floor, yaw). The bow half leans, so what stands there follows `leaning`
    for (m, x, sz, y, yaw) in [("fridge", 2.95f32, 8.62f32, 7.9f32, S), ("bench", -5.35, 14.6, 7.9, E),
        ("bed", -4.2, 20.4, 11.4, N), ("desk", 0.0, 9.7, 11.4, S), ("bookshelf", 4.95, 20.4, 11.4, W), ("rug", 0.6, 18.4, 11.4, 0.2), ("cabinet", -3.8, 12.2, 14.9, E), ("chair", 2.6, 20.6, 14.9, 2.6),
        ("crate_stack", 5.6, 38.0, 0.9, W), ("crate_stack", -1.8, 43.0, 0.9, 0.3), ("barrel", -2.6, 49.0, 0.9, 0.0), ("barrel", -3.4, 49.5, 0.9, 1.0), ("barrel", 7.2, 45.6, 0.9, 0.0), ("pallet", 4.6, 47.4, 0.9, 0.2), ("crate_wood", 4.6, 47.4, 1.06, 0.5), ("barrel", -6.9, 30.4, 0.9, 0.0), ("barrel", -6.8, 31.3, 0.9, 0.0), ("crate_wood", 6.6, 50.6, 4.4, 0.2), ("barrel", 6.4, 20.0, 4.4, 0.0), ("crate_stack", 5.6, 31.6, 7.9, 0.1), ("barrel", -7.2, 45.0, 7.9, 0.0)] { s.put(m, x, sz - 66.0, yaw, Y::Abs(y), 1.0, WHITE) }
    for (m, x, y, sz, yaw) in [("crate_stack", -5.6f32, 0.9f32, 99.0f32, 0.2f32), ("crate_wood", 5.2, 0.9, 97.6, 0.6), ("barrel", 3.9, 0.9, 95.4, 0.0), ("barrel", -6.4, 4.4, 95.0, 0.0), ("crate_wood", 6.2, 4.4, 92.0, 0.4), ("shelf_store", 3.4, 7.9, 108.6, W), ("barrel", -4.6, 7.9, 112.0, 0.0), ("crate_wood", -5.0, 7.9, 108.0, 0.3)] { let q = leaning(x, y, sz); s.put(m, q.x, q.z, yaw, Y::Abs(q.y - 0.06), 1.0, WHITE) }
    // loot on board: absolute floors, so none of it falls into the sea
    let q = leaning(5.6, HOLD_FLOOR + 0.16, 87.5); let p2 = s.w(q.x, q.z); s.p.loot.push(LootAt { p: p2, kind: LootKind::Floor, yaw: W, y: Some(q.y + 0.03) }); // on the blanket behind the slid cargo in the bow
    for (x, sz, y, yaw, k) in [(4.6f32, 21.5f32, 7.9f32, W, LootKind::Chest), (-3.6, 10.5, 11.4, E, LootKind::Floor), (0.0, 19.0, 14.9, S, LootKind::Chest), (-6.6, 27.5, 0.9, E, LootKind::AmmoBox), (5.5, 36.0, 0.9, W, LootKind::Floor), (-6.0, 52.0, 4.4, E, LootKind::Floor)] { let q = s.w(x, sz - 66.0); s.p.loot.push(LootAt { p: q, kind: k, yaw, y: Some(y) }) }
}
/// The bow half lies IN the sand, not on it: a ridge pushed up along both sides and round the stem, and before the stem the furrow it ploughed before the tide drew it back a few metres.
/// The sea foams wherever the ground comes up to its surface, so the banks also draw the white line along the hull. World coordinates.
fn aground(p: &mut Plan) {
    p.form(&[(791.2, -40.0), (790.9, -26.0), (791.4, -14.0), (793.0, -5.0), (796.2, 3.0), (799.6, 8.4)], 0.9, 2.4, 3.8, 0.0);
    p.form(&[(809.6, -34.0), (809.4, -22.0), (808.6, -12.0), (806.6, -3.0), (803.6, 4.0), (800.4, 8.6)], 0.8, 1.7, 3.2, 0.0);
    p.form(&[(796.6, 5.6), (800.2, 9.6), (804.0, 5.4)], 1.2, 1.7, 3.2, 0.0);
    p.form_profile(&[(800.0, 8.6), (800.4, 15.0), (801.6, 24.5)], &[(-5.0, 0.0), (-2.6, 0.85), (-1.1, -0.65), (1.1, -0.65), (2.5, 0.7), (4.6, 0.0)], 4.0, 0.0);
}
/// Floor of the holds above the sea, as HOLD in region_east.rs.
const HOLD_FLOOR: f32 = 0.9;
/// A point of the bow half (ship coordinates) after the hull pitched up 3.5 degrees and rolled 5 to the east; metres from (800, -50). Same frame as in region_east.rs.
fn leaning(x: f32, y: f32, s: f32) -> Vec3 { let q = Quat::from_rotation_z(-5f32.to_radians()) * Quat::from_rotation_x(-3.5f32.to_radians()) * vec3(x, y, s - 72.0); q + vec3(0.0, 0.0, 6.0) }
/// The trodden way over the beach, world (x, z).
const WAY: &[(f32, f32)] = &[(814.5, 71.0), (817.4, 61.0), (819.5, 51.0), (819.6, 40.0), (819.8, 30.0), (818.6, 17.0), (815.8, 0.0)];
/// The sand arm south of the wreck: petals in the beach, five huts, palms, limestone to hide behind. World coordinates throughout.
fn arm(p: &mut Plan, seed: u64) { let sunk = if seed == ARM_SEED { -0.3 } else { 0.0 };
    p.claim("east", vec2(786.0, 22.0), vec2(884.0, 178.0), false);
    p.looks.push(Look { lo: vec2(784.0, 8.0), hi: vec2(896.0, 180.0), fade: 14.0, tint: [1.18, 1.14, 1.04], grass: 0.25 });
    // the way: trodden shell from the huts past the petals to the ramp in the bow, sand on its left, dune grass on its right. Laid before the sand: what lies first stays
    for w in WAY.windows(2) { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let n = a.distance(b).ceil() as i32; for i in 0..n { let q = a.lerp(b, i as f32 / n as f32); p.paves.push(Pave { lo: q - 0.95, hi: q + 0.95, cover: Cover::Gravel }) } }
    // dune grass in tongues, no straight edge anywhere
    for j in 0..17 { let z = 25.0 + j as f32 * 2.0; let q = ((z - 41.0) / 17.0).clamp(-1.0, 1.0); let w = 8.6 * (1.0 - q * q).sqrt(); let h = |i: i32| math::hash2(j, i, 77); let (a, b) = (831.5 + 2.4 * (z * 0.21).sin() - w * (0.7 + 0.5 * h(1)), 831.5 + 2.4 * (z * 0.21).sin() + w * (0.6 + 0.5 * h(2))); if b - a > 1.5 { p.paves.push(Pave { lo: vec2(a.max(822.0), z - 1.0), hi: vec2(b, z + 1.0), cover: Cover::Lawn }) } }
    p.looks.push(Look { lo: vec2(826.0, 31.0), hi: vec2(837.0, 51.0), fade: 7.0, tint: [1.0, 1.0, 0.92], grass: 3.4 });
    // bleached shell sand up to the first huts; behind them grass comes through in patches
    for (x0, z0, x1, z1) in [(784.0f32, 14.0f32, 821.5f32, 56.0f32), (821.0, 14.0, 842.0, 23.0), (790.0, 50.0, 832.0, 72.0), (812.0, 70.0, 832.0, 112.0), (850.0, 60.0, 872.0, 108.0)] { p.paves.push(Pave { lo: vec2(x0, z0), hi: vec2(x1, z1), cover: Cover::Sand }) }
    let mut s = Site::new(p, "Petal Beach", 840.0, 90.0, 3.7, 70.0, false, seed); let c = s.c; let mut feet: Vec<(f32, f32, f32)> = vec![]; let mut put = |m: &str, x: f32, z: f32, yaw: f32, up: f32, k: f32| s.put(m, x - c.x, z - c.y, yaw, if up == 0.0 { Y::Ground } else { Y::Up(up) }, k, WHITE);
    // petals come ashore in a loose line from the bow door; thirteen here, five more are roofs, five are still missing (the ring, the boat, the south islet, two pools)
    for (x, z, yaw, stand) in [(808.0f32, 29.0f32, 0.5f32, true), (816.5, 27.0, -0.35, true), (800.0, 37.0, 1.9, false), (826.5, 30.0, 0.9, false), (812.0, 41.5, 2.6, false), (836.0, 40.0, -0.8, true), (806.0, 57.0, 0.3, false), (842.0, 57.0, 1.3, false), (818.0, 76.0, 2.2, false), (850.0, 82.0, 0.2, false), (822.0, 104.0, 1.0, true), (858.0, 112.0, 2.0, false), (838.0, 138.0, 0.6, false)] { put(if stand { "east/petal_stand" } else { "east/petal_side" }, x, z, yaw, sunk, 1.0); feet.push((x, z, 2.6)) }
    put("east/petal_sledge", 813.0, 17.5, 0.42, 0.0, 1.0);
    for (m, x, z, yaw) in [("east/petal_hut", 823.8f32, 44.0f32, 0.35f32), ("east/petal_hut", 834.0, 68.0, 1.3), ("east/petal_hut", 852.0, 98.0, -0.5), ("east/petal_hut", 834.0, 118.0, 0.9), ("east/petal_hut_one", 856.0, 134.0, 0.2)] { put(m, x, z, yaw, 0.0, 1.0) }
    // limestone: one piece of cover every fifteen metres or so, three lanes between
    for (m, x, z, yaw, k) in [("east/clint_a", 798.0f32, 47.5f32, 0.8f32, 1.0f32), ("east/clint_c", 816.0, 48.0, 0.2, 1.0), ("east/clint_b", 838.5, 47.5, 1.1, 1.0), ("east/clint_a", 822.0, 64.0, 2.3, 1.0), ("east/clint_c", 808.0, 68.0, 0.7, 1.1), ("east/clint_b", 846.0, 70.0, 0.4, 1.0), ("east/clint_a", 860.0, 88.0, 1.5, 1.0), ("east/clint_c", 834.0, 88.0, 2.8, 1.0), ("east/clint_b", 842.0, 104.0, 0.1, 1.1), ("east/clint_a", 846.0, 122.0, 0.4, 1.0), ("east/clint_c", 826.0, 128.0, 1.9, 1.0), ("east/clint_a", 852.0, 152.0, 2.0, 1.1), ("east/clint_b", 832.0, 156.0, 0.6, 1.0)] { put(m, x, z, yaw, sunk, k); feet.push((x, z, if m.ends_with('b') { 2.2 } else { 2.9 })) }
    // palms lean over the lagoon side
    for (i, (x, z)) in [(805.0f32, 49.5f32), (808.5, 52.0), (830.5, 38.5), (838.0, 52.0), (814.0, 61.0), (827.0, 73.0), (843.0, 64.0), (846.0, 90.0), (856.0, 102.0), (828.0, 110.0), (842.0, 126.0), (862.0, 126.0), (836.0, 146.0), (858.0, 146.0), (846.0, 164.0)].into_iter().enumerate() { put(if i % 2 == 0 { "nature/palm_a" } else { "nature/palm_b" }, x, z, i as f32 * 2.1, 0.0, 0.92 + 0.05 * (i % 4) as f32) }
    for (i, (x, z)) in [(800.5f32, 49.5f32), (813.6, 49.4), (836.0, 45.0), (825.0, 66.0), (806.0, 70.0), (848.5, 71.5), (857.0, 90.5), (836.5, 90.0), (844.5, 106.0), (849.0, 124.0), (828.5, 129.5), (855.5, 154.0), (833.5, 44.0), (814.6, 56.8), (826.6, 53.4)].into_iter().enumerate() { put("east/agave", x, z, i as f32 * 1.7, 0.0, 0.8 + 0.12 * (i % 5) as f32) }
    for (i, (x, z)) in [(803.0f32, 27.0f32), (812.0, 25.0), (823.4, 31.5), (804.0, 42.0), (815.0, 34.0), (831.0, 35.0), (824.6, 55.6), (814.0, 53.0)].into_iter().enumerate() { put("east/tideline", x, z, i as f32 * 1.3, 0.0, 1.0) }
    // the tide line: thick with finds by the wreck, thinner and thinner to the south
    let (mut z, mut i) = (22.0f32, 0i32); while z < 172.0 { let h = |q: i32| math::hash2(i, q, 611); for east in [false, true] { let mut x = if east { 884.0f32 } else { 784.0 }; let st = if east { -0.5 } else { 0.5 }; while (784.0..=884.0).contains(&x) && nat(x, z) < 0.75 { x += st } if !(784.5..=883.5).contains(&x) || (east && i % 2 == 0) { continue }
            let (m, k) = match (h(3 + east as i32) * 10.0) as i32 { 0 => ("pallet", 1.0), 1 => ("barrel", 1.0), 2 if z < 80.0 => ("crate_wood", 0.9), 2 | 3 if z > 80.0 => continue, 4 => ("nature/palm_young", 0.45 + 0.3 * h(5)), _ if z > 80.0 && (i + east as i32) % 3 != 0 => continue, _ => ("east/tideline", 0.7 + 0.5 * h(5)) }; put(m, x + 1.6 * (h(7) - 0.5), z + 2.0 * (h(8) - 0.5), h(9) * 6.28, if m == "east/tideline" { 0.0 } else { -0.12 }, k) } z += 3.2 + z * 0.045; i += 1 }
    // what grows on the southern sand: tufts in loose groups, a few seedlings of the palms
    for i in 0..46 { let h = |q: i32| math::hash2(i, q, 913); let g = i / 6; let (cx, cz) = (798.0 + 58.0 * math::hash2(g, 1, 914), 84.0 + 82.0 * (g as f32 + 0.5) / 8.0); let (x, z) = (cx + 7.0 * (h(1) - 0.5), cz + 6.0 * (h(2) - 0.5)); if nat(x, z) < 1.1 { continue } put(["nature/grass_dry_a", "nature/grass_tall_a", "nature/grass_dry_a", "nature/palm_young"][if i % 6 == 5 { 3 } else { i as usize % 3 }], x, z, h(3) * 6.28, 0.0, 0.7 + 0.5 * h(4)) }
    // footprints: from the bow door to the first hut, on to the second, and one single line down to the water
    let mut i = 0; for w in WAY.windows(2) { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let d = b - a; let n = (d.length() / 2.45).round() as i32; for j in 0..n { i += 1; if i % 9 == 5 { continue } let q = a + d * ((j as f32 + 0.5) / n as f32); put("east/way_boards", q.x, q.y, (-d.x).atan2(-d.y) + if i % 2 == 0 { PI } else { 0.0 }, 0.0, 1.0) } }
    for path in [&[(817.6f32, 13.0f32), (814.0, 16.5), (811.5, 21.0)][..], &[(826.5, 48.5), (830.0, 55.0), (832.6, 63.5)], &[(836.0, 72.0), (843.0, 84.0), (849.5, 93.5)], &[(820.0, 43.5), (813.0, 38.5), (802.0, 32.0), (793.5, 29.0)]] { for w in path.windows(2) { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); let d = b - a; let n = (d.length() / 2.4) as i32; let yaw = (-d.x).atan2(-d.y); for i in 0..n { let q = a + d * ((i as f32 + 0.5) / n as f32); put("east/steps_sand", q.x + 0.2 * (math::hash2(i, 1, 5) - 0.5), q.y, yaw, 0.0, 1.0) } } }
    mounds(p, seed, &feet); let mut s = Site::new(p, "Petal Beach", 840.0, 90.0, 3.7, 70.0, false, seed);
    for (k, x, z, yaw) in [(LootKind::Chest, 824.6f32, 45.6f32, W), (LootKind::Floor, 834.0, 66.5, N), (LootKind::Floor, 852.0, 99.0, N), (LootKind::AmmoBox, 834.6, 119.0, N), (LootKind::Chest, 856.0, 135.4, S), (LootKind::Floor, 811.0, 44.0, N)] { s.loot(k, x - c.x, z - c.y, yaw) }
}
/// Natural ground of the arm on the match's island (world seed 1), 5 m lattice from (780, 10), centimetres + 500. Sampled without the mounds.
const ARM_SEED: u64 = 1; const NAT: &[&str] = &[
    "1d81e61ec1e92082152142142132131de1a919a18e17f16915414313712710d0e8",
    "1fb21d22a22421721c21c20c1f21ec1dd1c71b21a519b18b17616015114212b117",
    "23724124a24e24924924823e22d20b1f21e41d01bd1af1a119017916515814312e",
    "25125526026926726626425924e2402282071f01db1c71b81a819117d16d158142",
    "26e27327a28928c28e28f28027225f24b23d22b1fe1e51d31c21a919217f16b153",
    "28429029d2b12b92bc2ba2aa2a029426d25124423720a1e91d71c21a919317e162",
    "2772832952af2c42d82da2cc2c12be2a727425624923820f1f11de1c61ae197179",
    "25e26d27f2952b32d62ed2ed2e12d52c72a927825b24c23c2201f41df1c91ae18d",
    "24b25d26c2792952c12e530030c2f92dd2c62ad28a26925123f2181f01de1c219f",
    "23a24b25726427829d2d03033273242fd2db2c12ab29126e25623c2101f01d71b5",
    "2132362432532682852be2fb31d3373272f82d12b72a928b2632482332051e71cb",
    "1e920323524925b27629e2cd2fb3233393162e82cc2be2a327325624722f1f31da",
    "1d21e92182402502672822a32d030633633730d2eb2d82c42942672582432091e3",
    "1c41da1f322c24425a2762932b52e732035133b30e2ee2dc2b127826024e22d1f1",
    "1ba1d01e420123424e26a2802982c23033433503233032ee2c027d26225323f20f",
    "1ae1c71db1ee20c23c25626b2812ac2e93273573363172ff2d4289263256247224",
    "1a01bc1d11e21f22242452582712992cb30334834b3263062df29f27025f24b22b",
    "1941af1c41d61e820b23b24d2662852b42f133d3653353092d92a728026925423b",
    "18619f1b81cf1e11f622f24725d2782ac2ee3383713523172e42b628e274260249",
    "17f1961ab1c41d71eb21423c25226d2992de32436236432f2fa2c429928126c256",
    "17a1921a51bc1d01e52002372502692882c530733f35e34030b2d62ac29227c265",
    "16b1861a01b61cf1e41f923425226d28d2ca3063343633553202f32ce2aa28f275",
    "15b1791961ae1cb1e21f422a24e26c2992df31534437636f33e3152f22c92a0285",
    "1561761901ae1cb1e21f823025026a29a2ea31d35438838835d33d31a2ea2bb29f",
    "1541771931b21cb1df1f522b24c2652952ea3223603943a638736b3453112e12bf",
    "1511761921b21ca1dd1f322c24b2622942e53203613943b23a138c36c34430e2e3",
    "1541771941b61d21e51fd2392502642952de31e3653963b43b039f39137a33c2ff",
    "1541771961bb1da1ef21323c2512672a42e532336d3a53c83c73b73a438f35431d",
    "1541761961bc1de1f321d2412552722b92f333837c3c03ee3ec3e03d83be37c341",
    "1511751961bb1dd1f121b2432582792c22fe35139d3e042042940f4093e73ab369",
    "14e1751971bb1db1f121c24325927a2cc3113663b23fb4454604494394113d338a",
    "14f1751961b91d91f022024625d2812d932236c3b740d46648a48647d4443f43a4",
    "1591781941b41d51ed21b24625e28a2e23273713be4144814b74b849d45e41a3c1",
    "16417c1931b31d41ec21524426029a2ea3273713bf4214904d64d049b4614233ce",
    "16b17e1981ba1da1f122224926c2af2ee32936e3bb4294a64ec4e94b647642d3dc"];
fn nat(x: f32, z: f32) -> f32 { let q = vec2(((x - 780.0) / 5.0).clamp(0.0, 20.99), ((z - 10.0) / 5.0).clamp(0.0, 33.99)); let at = |i: usize, j: usize| NAT.get(j).and_then(|r| r.get(i * 3..i * 3 + 3)).and_then(|s| i32::from_str_radix(s, 16).ok()).unwrap_or(500) as f32 * 0.01 - 5.0;
    let (i, j) = (q.x as usize, q.y as usize); let (u, v) = (q.x.fract(), q.y.fract()); math::lerp(math::lerp(at(i, j), at(i + 1, j), u), math::lerp(at(i, j + 1), at(i + 1, j + 1), u), v) }
/// Sand blown against the feet of petals and stones: one tiny pad per metre, each setting one height (idea of the plain's designer). The things themselves stand 0.3 m deeper.
fn mounds(p: &mut Plan, seed: u64, feet: &[(f32, f32, f32)]) { if seed != ARM_SEED { return }
    let mut v = vec![]; for z in 12..178 { for x in 784..884 { let q = vec2(x as f32, z as f32); let d = feet.iter().map(|f| { let e = q - vec2(f.0 - 0.5, f.1 - 0.3); 0.42 * (-(e.x * e.x * 0.8 + e.y * e.y) / (f.2 * f.2)).exp() }).fold(0.0f32, f32::max); if d > 0.02 { v.push((x % 4 == 0 && z % 4 == 0, Pad { c: q, half: Vec2::splat(0.3), y: nat(q.x, q.y) + d, blend: 0.0 })) } } }
    v.sort_by_key(|a| a.0); p.pads.extend(v.into_iter().map(|a| a.1)) }
/// Harvest, surface and solidity of this region's own meshes (`east/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> { let i = |harvest, surface, solid| Some(Info { harvest, surface, solid }); let hv = |res, hp, yield_| Some(Harvest { res, hp, yield_ });
    if name.starts_with("wreck") || name == "drum" { return i(None, Surface::Metal, true) } if matches!(name, "dish_base" | "ring_seat" | "hark") { return i(None, Surface::Rock, true) } if name.starts_with("clint") { return i(hv(Resource::Brick, 420.0, 48), Surface::Rock, true) }
    match name { "petal_side" | "petal_stand" => i(hv(Resource::Metal, 260.0, 30), Surface::Metal, true), "petal_hut" | "petal_hut_one" => i(hv(Resource::Wood, 300.0, 30), Surface::Wood, true), "ring_map" => i(None, Surface::Rock, false), "cave" => i(None, Surface::Rock, true), "agave" => i(None, Surface::Foliage, false), "tideline" | "steps_sand" | "way_boards" => i(None, Surface::Sand, false), _ => None } }

// MOVER 1, the great dish (for Living World). Mesh `east/drum`: drum, yoke and bowl in one piece, turning on `east/dish_base`. Both stand at (725, 31.9, -385) with yaw DISH_YAW.
//   Hinge: vertical axis through (725, -385), the origin of both meshes. States: "ship" (as placed, bowl on the freighter's knock room) and "boat" = 0.8244 rad (47.2 degrees)
//   clockwise from above, i.e. -0.8244 about +Y (bowl on the empty launch slip, west shore). 12 s each way. Only in "boat" the drum's opening stands before the door to the vault stair.
//   Trigger: the lever on the base, object space (1.95, 5.6, 6.3), people stand at (1.95, 4.2, 7.3). Each use goes to the other state; no use while it turns.
//   People: it waits while anyone stands 4.7 to 6.2 m from the axis at 3.9 to 7.5 m height, from the door (+Z) to 65 degrees towards +X. Gallery and platform do not turn; the bowl passes 3 m above heads.
//   Whichever way it stands, the vault is reached by the service door in the plinth (`side_door` in region_east.rs) and by the passage under the promenade.
