//! Region `south`: Copperleaf, Glasswort Co-op, Port Ballast. Area (x; z): 220..950; 230..900. Plan: docs/REGIONS.md. This file belongs to the region's designer.
use super::*;
use crate::out::Info;

/// Everything this region puts on the island: the old places until the Island director switches over to `region_new`.
pub fn region(p: &mut Plan, seed: u64) {
    super::coast::port_ballast(p, seed);
    super::inland::glasswort(p, seed);
    super::inland::copperleaf(p, seed);
}
/// The rebuilt region. So far: Port Ballast.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) {
    port(p, seed); if TABLE_FOR_TWO { table_for_two(p, seed) } super::towns::tub_yard(p, vec2(74., 52.)); // the bathtub yard stays where it has been since build 7; the two tubs that were kept move to the free end of the quay, the ship lies in front of their old view
    super::inland::glasswort(p, seed);
    super::inland::copperleaf(p, seed);
}
/// Harvest, surface and solidity of this region's own meshes (`south/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    let metal = matches!(name, "ship_stern" | "ship_hold" | "ship_bow" | "ship_house" | "ship_cover" | "ship_ramp" | "ship_door" | "ship_gangway" | "crane_yard" | "crane_trolley" | "box_vinegar" | "box_glass" | "box_salt" | "box_hung" | "box_open" | "box_tipped" | "box_office" | "wagon" | "quay_shed" | "boat_trestle" | "siding" | "siding_end" | "siding_west" | "glass_bay" | "inn_jug" | "inn_name" | "customs_name" | "customs_gate");
    // ten metres of pipe at a time would vanish under one pickaxe: only the fallen hatch covers break
    if name.starts_with("barrel") && name != "barrel_door" { return Some(Info { harvest: None, surface: Surface::Wood, solid: true }) }
    if name == "glass_pane" { return Some(Info { harvest: Some(Harvest { res: Resource::Metal, hp: 35.0, yield_: 2 }), surface: Surface::Glass, solid: true }) } // goes at a few shots
    if metal { Some(Info { harvest: None, surface: Surface::Metal, solid: true }) } else if matches!(name, "salt_pan" | "salt_pool" | "salt_heap" | "quay_wall" | "quay_stones" | "floor_west" | "floor_east") { Some(Info { harvest: None, surface: Surface::Concrete, solid: true }) } else { None }
}

// ---------- Port Ballast ----------
/// The colours of the trade: copper for vinegar, salt white for salt, bottle green for glass. Plum and mustard are strays from elsewhere.
const fn hex(h: u32) -> [u8; 3] { [(h >> 16) as u8, (h >> 8) as u8, h as u8] }
const COPPER: [u8; 3] = hex(0xB9552F); const SALT: [u8; 3] = hex(0xF0E9DA); const BOTTLE: [u8; 3] = hex(0x35765A); const PLUMB: [u8; 3] = hex(0x7A4A6B); const STRAY: [u8; 3] = hex(0xD9A23A);
/// Quay level, sea edge of the quay, middle of the ship.
const Q: f32 = 3.9; const EDGE: f32 = 765.0; const SHIP: Vec2 = vec2(597.0, 777.0);
/// The trade port. Story: a crate too many. Everything the south makes is loaded here into the "Fair Measure", and she sits on the bottom at her own berth
/// because nobody dared to say stop. Landmark: the weigh-beam crane, its needle in the coral, holding the next box over the hold.
fn port(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Port Ballast", 610., 705., 4., 110., true, seed);
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32, tint: [u8; 3]| { let c = s.c; s.put(m, x - c.x, z - c.y, yaw, Y::Abs(y), 1.0, tint) };
    // ground: yard, the bank above it, asphalt
    s.pad(0., 8., 78., 48.5, 1.6); s.pad(0., -20., 78., 20., 12.); s.pad_y(10., -76., 62., 15., 13., 12.); 
    // one sheet of asphalt under the whole yard: a paved area draws its worn rim outside itself, and that rim wins over any smaller area beside it, so two of them leave a green seam. The line runs out east on its own shelf, a basin bites into the quay
    s.pad(93., 15.5, 15., 14.5, 3.); s.pad(106., -3.8, 28., 8., 7.); s.pad_y(98.5, 47.5, 17., 15., 1.6, -2.4);
    for (x0, z0, x1, z1, c) in [(535.0f32, 668.0f32, 688.0f32, 763.0f32, Cover::Asphalt), (612., 652., 634., 674., Cover::Asphalt), (678., 706., 706., 728., Cover::Asphalt), (684., 696., 744., 706.5, Cover::Gravel), (704., 709., 717., 731., Cover::Dirt), (560., 660., 598., 668., Cover::Dirt), (599., 620.5, 636., 629., Cover::Gravel), (650., 661., 688., 669., Cover::Gravel)] { let c0 = s.c; s.pave(x0 - c0.x, z0 - c0.y, x1 - c0.x, z1 - c0.y, c) }
    s.street(&[(62., -72.), (-50., -72.)], 3.4, Cover::Asphalt);
    // the footway of the bank street turns into the mouth of the ballast road: `place::footways` lays whole pieces and stops 3.4 m short of the tar
    { let c = s.c; s.put("world/pavement_corner", 644.6 - c.x, 629.55 - c.y, E, Y::Ground, 1.0, WHITE) }
    // quay edge
    for i in 0..16 { abs(&mut s, "south/quay_wall", 536.5 + 10.0 * i as f32, EDGE - 0.5, S, Q, WHITE) } for z in [743.4f32, 753.4, 760.0] { abs(&mut s, "south/quay_wall", 691.0, z, E, Q, WHITE) } for i in 0..3 { abs(&mut s, "south/quay_wall", 696.5 + 10.0 * i as f32, 738.0, S, Q, WHITE) } abs(&mut s, "south/floor_west", 571.0, 715.0, N, Q, WHITE); abs(&mut s, "south/floor_east", 655.0, 712.0, N, Q, WHITE);
    // ---- the ship, aground at her berth
    for (m, dx, y) in [("ship_stern", -40.0, 0.0f32), ("ship_hold", -17.5, 0.0), ("ship_hold", 7.5, 0.0), ("ship_bow", 20.0, 0.0), ("ship_house", -38.5, 8.5)] { abs(&mut s, &format!("south/{m}"), SHIP.x + dx, SHIP.y, N, y, WHITE) }
    abs(&mut s, "south/ship_ramp", SHIP.x + 15.0, SHIP.y - 10.0, N, 4.5, WHITE); abs(&mut s, "south/ship_door", SHIP.x - 10.0, SHIP.y - 10.0, N, 4.5, WHITE); abs(&mut s, "south/ship_gangway", SHIP.x - 24.8, SHIP.y - 10.0, N, 8.5, WHITE);
    for dx in [-23.8f32, -19.5] { abs(&mut s, "south/ship_cover", SHIP.x + dx, SHIP.y, N, 9.48, WHITE) } for dx in [1.2f32, 5.4] { abs(&mut s, "south/ship_cover", SHIP.x + dx, SHIP.y, N, 9.48, WHITE) }
    // deck cargo: she was full, and they went on
    for (dx, dz, n, m, t) in [(0.4f32, -3.2f32, 3, "box_glass", BOTTLE), (0.4, 3.3, 3, "box_vinegar", COPPER), (3.0, -3.2, 3, "box_vinegar", COPPER), (3.0, 3.3, 2, "box_salt", SALT), (5.6, -3.2, 2, "box_salt", SALT), (5.6, 3.3, 1, "box_glass", BOTTLE)] { for i in 0..n { abs(&mut s, &format!("south/{m}"), SHIP.x + dx, SHIP.y + dz, if i == 1 { S } else { N }, 9.83 + 2.61 * i as f32, t) } }
    // ---- the crane over the after hold, its box still in the air
    let cx = SHIP.x - 17.5; abs(&mut s, "south/crane_yard", cx, 754.0, S, Q, WHITE); abs(&mut s, "south/crane_trolley", cx, SHIP.y, N, 18.9, WHITE); abs(&mut s, "south/box_hung", cx, SHIP.y, N, 16.29, SALT);
    // cargo in the holds: stacks to climb, racks of jars along the sides
    let hold = |s: &mut Site, m: &str, dx: f32, dz: f32, yaw: f32, y: f32, t: [u8; 3]| abs(s, m, SHIP.x + dx, SHIP.y + dz, yaw, y, t);
    for (m, dx, dz, yaw, y, t) in [("box_vinegar", -11.6f32, 1.0f32, N, 0.5f32, COPPER), ("box_vinegar", -23.4, 1.6, N, 0.5, COPPER), ("box_vinegar", -23.4, 1.6, N, 3.11, COPPER), ("box_glass", -17.6, 3.4, W, 0.5, BOTTLE), ("box_glass", 2.2, 1.4, N, 0.5, BOTTLE), ("box_glass", 2.2, 1.4, N, 3.11, BOTTLE), ("box_salt", 13.0, -1.0, N, 0.5, SALT), ("box_open", 7.6, -3.2, W, 0.5, BOTTLE)] { hold(&mut s, &format!("south/{m}"), dx, dz, yaw, y, t) }
    for x in [-26.5f32, -23.9, -15.0, -12.4, -9.8, 0.0, 2.6, 11.0, 13.6] { hold(&mut s, "south/jar_rack", x, 9.0, N, 0.5, WHITE) } for x in [-13.5f32, -10.9, -8.3, 1.0, 3.6, 13.6] { hold(&mut s, "south/jar_rack", x, -9.0, S, 0.5, WHITE) }
    // purser's store: jars on three sides, the way through them is not drawn on any plan
    for (x, z, yaw) in [(-37.2f32, -3.5f32, N), (-32.2, -3.5, N), (-38.0, -6.6, E)] { hold(&mut s, "south/jar_rack", x, z, yaw, 4.5, WHITE) }
    for (k, dx, dz, y, yaw) in [(LootKind::Chest, -33.0f32, -6.6f32, 4.5f32, S), (LootKind::Chest, -44.5, 3.0, 0.5, W), (LootKind::Chest, 30.0, 0.0, 4.5, W), (LootKind::Chest, -34.0, 5.6, 20.5, W), (LootKind::AmmoBox, -36.0, -5.2, 8.5, N), (LootKind::Floor, -40.0, 3.6, 8.5, 0.), (LootKind::Floor, 8.6, 1.5, 0.5, 0.), (LootKind::Floor, -17.5, 0.0, 0.5, 0.), (LootKind::Floor, 25.0, 2.0, 4.5, 0.), (LootKind::Floor, 41.0, 0.0, 10.1, 0.), (LootKind::Floor, -40.6, -4.6, 16.5, 0.), (LootKind::Floor, -46.0, -3.0, 4.5, 0.)] { s.p.loot.push(LootAt { p: SHIP + vec2(dx, dz), kind: k, yaw, y: Some(y) }) }
    s.p.loot.push(LootAt { p: vec2(cx, 733.0), kind: LootKind::Chest, yaw: N, y: Some(Q + 23.25) });
    // ---- pontoon on the sea side: out of the sea door, round the stern, back to the quay
    for x in [561.0f32, 551.0, 541.0] { abs(&mut s, "south/dock_float", x, 789.7, N, 0.0, WHITE) } for z in [782.2f32, 772.2] { abs(&mut s, "south/dock_float", 541.5, z, W, 0.0, WHITE) } abs(&mut s, "south/pontoon_up", 541.5, 769.8, N, 0.0, WHITE);
    // floats in the slit between quay and hull: nobody who falls in is trapped, they lead west to the same stair
    for i in 0..8 { abs(&mut s, "south/dock_float", 549.0 + 10.0 * i as f32, 766.3, N, 0.0, WHITE) }
    // ---- the stacks. Heights climb 1-2-3 towards the ship, a cross alley after every four boxes
    let zs = [677.0f32, 683.4, 689.8, 696.2, 707.6, 714.0, 720.4, 726.8]; let stack = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, n: usize, t: [u8; 3], from: usize| { for i in from..n { let j = ((x * 7.3 + z * 3.1 + i as f32 * 5.7).sin() * 43758.5).fract(); abs(s, &format!("south/{m}"), x + j * 0.06, z - j * 0.05, yaw + if j > 0.5 { S } else { 0.0 }, Q + 0.05 + 2.61 * i as f32, t) } };
    for (c, (x, hs)) in [(537.6f32, "12232333"), (540.2, "11222233"), (547.6, "12231323"), (550.2, "22332333"), (557.8, "11222332"), (560.4, "12121223"), (568.0, "11211122")].into_iter().enumerate() { for (i, h) in hs.bytes().enumerate() { let n = (h - b'0') as usize; if c == 3 && i == 5 { continue } if c == 3 && i == 4 { stack(&mut s, "box_vinegar", x, zs[i], N, n, COPPER, 1); continue } let t = if (c, i) == (2, 4) { PLUMB } else { COPPER }; stack(&mut s, "box_vinegar", x, zs[i], N, n, t, 0) } }
    // the white field: set down by a crane driver in a hurry. One tipped and run out, one opened, two knocked together as the tally office, the rest in ones and twos
    for (m, x, z, yaw, n, t) in [("box_salt", 588.6f32, 677.2f32, 0.03f32, 2usize, SALT), ("box_salt", 591.2, 676.6, 0.03, 1, SALT), ("box_salt", 605.2, 674.8, W + 0.1, 1, SALT), ("box_salt", 605.6, 677.6, W + 0.02, 2, SALT), ("box_salt", 609.6, 690.4, -0.07, 2, SALT), ("box_salt", 603.4, 694.4, 0.24, 1, STRAY), ("box_salt", 588.3, 711.6, 0.05, 2, SALT), ("box_salt", 591.0, 712.4, 0.05, 1, SALT), ("box_salt", 595.4, 730.2, W - 0.06, 2, SALT), ("box_salt", 603.4, 724.8, 0.06, 1, SALT)] { stack(&mut s, m, x, z, yaw, n, t, 0) }
    abs(&mut s, "south/box_tipped", 588.6, 691.6, E + 0.2, Q + 0.03, WHITE); abs(&mut s, "south/box_office", 604.6, 712.4, E, Q + 0.05, SALT);
    // what stands about between the boxes: goods waiting, goods forgotten, always beside a lane and never in it
    for (m, x, z, yaw) in [("pallet", 612.4f32, 731.6f32, 0.2f32), ("crate_wood", 612.2, 731.8, 0.5), ("pallet", 613.4, 680.6, 0.1), ("pallet", 613.2, 680.4, 0.5), ("barrel", 614.8, 682.4, 0.), ("barrel", 614.0, 683.2, 1.), ("crate_stack", 611.4, 671.6, 0.3), ("pallet", 598.4, 690.2, 0.1), ("crate_wood", 597.9, 692.8, 0.7), ("pallet", 583.2, 729.6, 0.), ("crate_stack", 583.0, 725.2, 0.2), ("traffic_cone", 592.6, 687.0, 0.), ("traffic_cone", 598.0, 687.6, 0.), ("traffic_cone", 597.6, 695.4, 0.), ("traffic_cone", 618.4, 698.4, 0.), ("traffic_cone", 626.6, 704.0, 0.), ("wheelbarrow", 595.4, 695.0, 2.4), ("barrel", 611.6, 708.0, 0.), ("barrel", 612.4, 708.6, 0.), ("pallet", 630.6, 721.4, 1.2), ("crate_wood", 630.4, 690.8, 0.2), ("pallet", 631.6, 692.0, 0.9), ("crate_stack", 646.4, 727.8, 0.4), ("pallet", 573.0, 716.0, 0.3), ("pallet", 572.8, 716.1, 0.9), ("barrel", 573.4, 714.0, 0.), ("wheelbarrow", 581.0, 678.4, 2.8), ("barrel", 574.6, 681.6, 0.), ("barrel", 574.0, 682.5, 1.2), ("crate_wood", 574.2, 690.0, 0.3), ("pallet", 584.4, 684.6, 0.4), ("traffic_cone", 582.6, 699.0, 0.), ("traffic_cone", 582.6, 703.4, 0.), ("crate_stack", 573.8, 706.4, 0.6), ("barrel", 584.6, 719.0, 0.), ("traffic_cone", 575.4, 739.0, 0.), ("traffic_cone", 582.2, 739.0, 0.), ("crate_stack", 574.4, 676.4, 0.), ("traffic_cone", 609.8, 744.6, 0.), ("traffic_cone", 615.6, 746.8, 0.), ("crate_stack", 636.8, 704.4, 0.2), ("barrel", 646.0, 704.0, 0.)] { let c = s.c; let up = if matches!(m, "crate_stack" | "barrel") && z > 703.5 && z < 706.0 && x > 632.0 { 1.12 } else { 0.03 }; s.put(m, x - c.x, z - c.y, yaw, Y::Abs(Q + up), 1.0, WHITE) }
    // the line: a shed over it in the yard, a second where it leaves the yard, three wagons
    for x in [641.0f32, 711.0] { abs(&mut s, "south/quay_shed", x, 701.2, N, Q, WHITE) } for x in [597.0f32, 637.0, 713.0] { abs(&mut s, "south/wagon", x, 701.2, if x > 700.0 { S } else { N }, Q - 0.01, WHITE) } abs(&mut s, "south/box_salt", 595.6, 701.2, W, Q + 1.14, SALT); abs(&mut s, "south/box_glass", 714.6, 701.2, W, Q + 1.14, BOTTLE);
    for (x, z, yaw) in [(601.2f32, 687.4f32, 0.95f32), (611.6, 740.6, S + 0.5), (646.6, 711.6, W), (570.4, 737.6, E + 0.3)] { abs(&mut s, "town/forklift", x, z, yaw, Q + 0.04, mesh::rgb(MUSTARD)) }
    for (x0, z0) in [(654.6f32, 706.6f32), (672.4, 706.6), (654.6, 725.2), (672.4, 725.2)] { let ne = x0 > 660.0; for (dx, dz, yaw, n) in [(3.2f32, 0.0f32, W, 2usize), (9.4, 0.0, W, if ne { 2 } else { 1 }), (0.0, 5.2, N, 2), (0.0, 11.6, N, 1), (12.4, 7.6, N, 2)] { stack(&mut s, "box_glass", x0 + dx, z0 + dz, yaw, n, BOTTLE, 0) } let q = vec2(x0 + 6.2, z0 + 7.0); s.p.loot.push(LootAt { p: q, kind: if ne { LootKind::Chest } else { LootKind::Floor }, yaw: S, y: None }) }
    // the hall's green glass front: a gallery one can walk through, twelve bays along the south side, every pane a piece of its own that breaks.
    // Ways in stand in front of the hall's two gates and its door (no lower panes there), both ends are open; a few panes are gone since the last gale.
    // The hall is set to the 5 m grid: its south wall stands at z = 690, the gallery 3 m in front of it
    let (hx, hz) = (655.0f32, 693.1f32); let ways = [4usize, 7, 10]; let gone = [(1usize, 2usize), (2, 1), (5, 2), (8, 0)]; let ph = 1.42f32;
    for i in 0..12usize { let x = hx + 1.25 + 2.5 * i as f32; abs(&mut s, "south/glass_bay", x, hz, S, Q, WHITE); for r in 0..3usize { if (r < 2 && ways.contains(&i)) || gone.contains(&(i, r)) { continue } abs(&mut s, "south/glass_pane", x, hz, S, Q + 0.07 + ph * r as f32, WHITE) } }
    for (m, x, z, yaw) in [("south/jar_rack", 657.4f32, 688.2f32, S), ("south/jar_rack", 660.0, 688.2, S), ("south/jar_rack", 670.6, 688.2, S), ("south/jar_rack", 679.6, 688.2, S)] { abs(&mut s, m, x, z, yaw, Q + 0.03, WHITE) }
    // ---- the back door in the west: the old quay's stones in broken rows, the line that once ran on, the ship's second boat ashore
    s.pad(-92., -3.8, 15.5, 4.5, 7.); { let c0 = s.c; s.pave(504. - c0.x, 698.4 - c0.y, 533. - c0.x, 704. - c0.y, Cover::Gravel) } if LONG_BARREL { abs(&mut s, "south/siding_end", 529.1, 701.2, N, Q, WHITE); abs(&mut s, "south/siding_west", 512.3, 701.2, N, Q, WHITE) } else { abs(&mut s, "south/siding", 518.0, 701.2, N, Q, WHITE) }
    abs(&mut s, "south/wagon", 511.4, 701.2, N, Q + 0.17, WHITE); abs(&mut s, "south/quay_stones", 511.2, 701.3, N, Q + 1.32, WHITE);
    if !LONG_BARREL { for (x, z, yaw) in [(511.0f32, 591.0f32, 0.3f32), (523.0, 604.0, -0.2), (522.6, 622.4, S - 0.05), (531.0, 647.0, 0.2), (530.4, 667.4, W + 0.1), (529.0, 744.0, S + 0.2), (527.4, 686.4, -0.08), (529.6, 713.4, W), (529.8, 719.6, W + 0.05)] { let c = s.c; s.put("south/quay_stones", x - c.x, z - c.y, yaw, Y::Ground, 1.0, WHITE) } abs(&mut s, "south/wagon", 524.6, 701.2, N, Q + 0.17, WHITE); abs(&mut s, "south/box_salt", 523.0, 701.2, W, Q + 1.32, PLUMB) }
    // broken lines, not single stones: 6.2 m from piece to piece where the wall still stands, gaps where a cart got through
    for (x, z, yaw) in [(503.6f32, 620.8f32, -0.03f32), (509.8, 621.0, -0.03), (528.8, 622.8, S - 0.05), (518.2, 641.0, W), (518.0, 647.2, W + 0.06), (505.4, 648.4, 0.35), (511.8, 669.8, 0.03), (518.0, 669.6, 0.03), (507.0, 739.0, 0.5), (543.6, 641.0, W), (549.6, 652.6, 0.1), (556.0, 652.6, 0.0), (562.2, 652.6, 0.0), (573.0, 652.6, S), (579.2, 652.6, S), (591.0, 652.6, 0.0), (597.2, 652.6, 0.0), (606.6, 652.6, S), (640.0, 652.6, 0.0), (646.2, 652.6, 0.0), (657.0, 652.6, S), (663.2, 652.6, S), (675.0, 652.6, 0.0), (686.0, 655.0, W),
        (520.6, 685.8, S), (698.6, 673.0, W), (698.8, 679.2, W)] { let c = s.c; s.put("south/quay_stones", x - c.x, z - c.y, yaw, Y::Ground, 1.0, WHITE) }
    { let c = s.c; let (x, z) = if LONG_BARREL { (515.6, 728.0) } else { (519.0, 727.0) }; s.put("south/boat_trestle", x - c.x, z - c.y, 0.25, Y::Ground, 1.0, WHITE) }
    if LONG_BARREL { long_barrel(&mut s) }
    // ---- buildings
    s.bld(60., -27.5, 2, Bld::new("industrial", Use::Warehouse, 6, 4, 2, Roof::Gable).hall(1).tint(0xF3EAD8).roof_tint(0x4F8A70)); let customs = s.bld(-35., -84., 2, Bld::new("brick", Use::Office, 6, 3, 2, Roof::Flat).roof_access().accent(TEAL)); s.p.blds[customs].seed ^= 0x51; /* another draw of the furniture: with the first one people got caught at a washbasin upstairs */ s.bld(57.5, -84., 2, Bld::new("brick", Use::Inn, 4, 2, 2, Roof::Gable).accent(AMBER).roof_tint(0xD88A5C));
    // ---- the bank: rail above the yard, cars, lamps
    s.fence("fence_chain", 5., (-52., -61.), (-7., -61.), &[24.]); s.fence("fence_chain", 5., (43., -61.), (68., -61.), &[17.]); s.fence("wall_stone", 5., (-7., -61.), (43., -61.), &[22., 27.]); for x in [-12., 2., 16., 30., 44.] { let c = s.w(x, -52.); s.p.clear.push((c, 13.)) } for x in [0., 18., 36.] { let c = s.w(x, -84.); s.p.clear.push((c, 12.)) } s.parking(-8., -80., 3.2, 0., 6, N); s.tint("van", 24., -79., 0.2, SALT); s.row("bench", -2., -63.4, 9., 0., 5, S); s.row("lamp_post", -46., -63., 24., 0., 5, S);
    if BANK_STREET { bank_street(&mut s) }
    // ---- quay furniture and the working yard
    s.row("lamp_post", -74., 40., 0., -34., 3, W); s.row("lamp_post", 38., 40., 0., -34., 3, E); s.row("barrier_road", 27., 56., 7., 0., 7, 0.); if LONG_BARREL { s.row("barrier_road", -65., 56., 7., 0., 2, 0.) } else { s.row("barrier_road", -72., 56., 7., 0., 3, 0.) }; for (x, z) in [(-70., 48.), (26., 46.), (44., 49.), (68., 46.), (22., 52.), (36., -20.)] { s.stores(x, z) } s.tint("van", 21., 22., 0.02, SALT); s.tint("car_pickup", 33., -26., W, COPPER); s.row("barrel", 47., -10.8, 1., 0., 5, 0.); s.prop("dumpster", 34., -36., W); for z in [-34., -30.5] { s.prop("gas_pump", 29., z, W) }
    for (x, z, k) in [(-59., -14., LootKind::Chest), (-49., 24., LootKind::Floor), (36., 34., LootKind::Chest)] { s.loot(k, x, z, S) } for (k, x, z, y) in [(LootKind::AmmoBox, 604.9f32, 713.4f32, 0.21f32), (LootKind::Chest, 641.0, 705.4, 1.1), (LootKind::Floor, 706.0, 705.0, 1.1)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: N, y: Some(Q + y) }) }
    // boxes somebody opened: what is in them lies just inside the doors, the only place in there a player can stand in front of
    for (x, z, yaw, t, what) in [(598.4f32, 679.2f32, -0.1f32, SALT, Some(LootKind::Floor)), (550.2, 707.6, N, COPPER, Some(LootKind::Floor)), (636.6, 686.0, W + 0.1, BOTTLE, Some(LootKind::Floor)), (640.4, 720.6, 0.05, BOTTLE, Some(LootKind::Floor)), (709.0, 722.0, W, COPPER, Some(LootKind::Chest)), (556.0, 745.0, W, COPPER, Some(LootKind::Floor)), (661.0, 756.6, W + 0.14, BOTTLE, Some(LootKind::Floor)), (588.0, 726.0, W + 0.2, SALT, Some(LootKind::Floor)), (609.4, 731.0, 0.14, SALT, None)] {
        abs(&mut s, "south/box_open", x, z, yaw, Q + 0.05, t); let q = Quat::from_rotation_y(yaw) * vec3(-0.46, 0.0, -2.5); if let Some(kind) = what { s.p.loot.push(LootAt { p: vec2(x + q.x, z + q.z), kind, yaw, y: Some(Q + 0.23) }) }
    }
    // main aisle: painted lanes down to the ramp, strays set down beside them so nobody crosses 20 m in the open
    for (m, x, z, yaw, n, t) in [("box_salt", 632.4f32, 678.0f32, 0.12f32, 1usize, SALT), ("box_vinegar", 631.0, 715.6, -0.08, 2, COPPER), ("box_glass", 700.0, 716.0, 0.2, 2, BOTTLE), ("box_salt", 634.0, 736.0, W + 0.1, 1, SALT), ("box_vinegar", 629.0, 748.0, W, 1, COPPER), ("box_glass", 648.0, 746.0, W - 0.06, 2, BOTTLE), ("box_salt", 621.0, 753.0, 0.1, 1, SALT)] { stack(&mut s, m, x, z, yaw, n, t, 0) }
    s.dock(74., 58., (0., 1.), 6, 1, 4);
}

// LIGHTS for World to place (x, y, z in world metres; warm = the lamp boxes already modelled at these spots, so the light has a visible source)
// LIGHT ship lower holds, warm, reach 9 m, on the frames at both sides: x 569.0 579.5 590.0 594.0 604.5 615.0; y 4.2; z 769.0 and 786.1. If only six may burn: x 569.0 590.0 615.0.
// LIGHT ship upper gallery, warm, reach 7 m: same x and z, y 8.2. Weaker than below: the open hatch gives daylight there.
// LIGHT ship open hatches, sky blue, reach 14 m, soft: (579.5, 9.0, 777) and (604.5, 9.0, 777). This is what shows the way out from below.
// LIGHT ship stern, engine room and mess, warm, reach 8 m: x 552.0 558.0 564.5; z 772 and 782; y 4.2 below, 8.2 above.
// LIGHT ship bow store, one only, copper, reach 6 m: (622.0, 8.2, 777). It leads to the chest.
// LIGHT tally office (604.6, 6.3, 712.4) warm, reach 5 m; loading sheds (641.0, 8.4, 701.2) and (711.0, 8.4, 701.2) warm, reach 10 m.

// MOVERS (none built; everything stands finished without them)
// MOVER crane box: south/crane_trolley with its box, path along the beam from (579.5, 777) to (579.5, 758), 12 s one way, 6 s rest at each end. Trigger: lever in the crane cab. People may stand on the box; it stops while somebody is under it lower than 3 m.
// MOVER ship door: south/ship_door, hinge at its lower edge on the quay side, shut to flat outwards in 4 s, then it is a second ramp. Trigger: wheel inside the after hold. Never closes on a person.

// VEHICLE forklift 611.6 740.6 3.6 beside the lane to the ramp
// VEHICLE van 631.0 727.0 0.0 painted bay, 3 m of lane free on its west side
// VEHICLE boat 706.0 748.0 0.0 the basin: 2.5 m of water, way out south

/// The switch: `false` and the salt pan behind the south-east beach is a meadow.
pub const TABLE_FOR_TWO: bool = true;
/// Middle and level of the pan.
const PAN: (f32, f32, f32) = (781.0, 533.0, 4.9);
/// Table for Two. Story: a dry salt pan, a table laid with a white cloth, the candle still burns. One chair is tucked in, one stands a step back; footprints go from it
/// to the brine, his shoes stand at the rim, his hat floats. Nothing comes back. What they came for is still under the table, and whoever fetches it stands
/// in the open: 40 m of white ground, three heaps of raked salt at the rim.
fn table_for_two(p: &mut Plan, seed: u64) {
    let (x, z, y) = PAN; let mut s = Site::new(p, "Table for Two", x, z, y + 0.1, 30.0, false, seed ^ 0x2A17); /* a pad lies 10 cm lower than its number */ s.pad(0.0, 0.0, 20.0, 16.5, 11.0); let c = s.c; s.p.clear.push((c, 27.0)); s.pave(-13.5, -10.5, 13.5, 10.5, Cover::Sand);
    for (m, dx, dz, yaw) in [("salt_pan", 0.0f32, 0.0f32, N), ("salt_pool", 13.8, 4.95, N), ("salt_table", 0.0, 0.0, N), ("salt_heap", -13.6, -5.6, 0.4), ("salt_heap", 7.4, -12.0, 2.3), ("salt_heap", -4.6, 12.4, 4.1)] { s.put(&format!("south/{m}"), dx, dz, yaw, Y::Abs(y), 1.0, WHITE) }
    s.p.loot.push(LootAt { p: c + vec2(0.0, -0.5), kind: LootKind::Chest, yaw: N, y: Some(y + 0.05) });
}
/// The switch: `false` and customs and inn are two plain houses again.
pub const BANK_STREET: bool = true;
/// The street above the quay. Story: everybody down here measures, nobody fairly. Customs has its pole in the air and a table full of things nobody declared;
/// the inn pours a hand below the line and says so on a jug taller than a man. Two tables stand by the jug, three across the street with the port in view.
fn bank_street(s: &mut Site) {
    const B: f32 = 12.0; // level of the bank; walls stand on the 5 m grid: customs up to x 590 and z 630, the inn from x 660 and up to z 625
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| { let c = s.c; s.put(m, x - c.x, z - c.y, yaw, Y::Abs(y), 1.0, WHITE) }; let on = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32| { let c = s.c; s.put(m, x - c.x, z - c.y, yaw, Y::Ground, 1.0, WHITE) };
    abs(s, "south/customs_name", 575.0, 630.12, S, B + 4.15); abs(s, "south/customs_name", 590.12, 621.0, E, B + 4.15); on(s, "south/customs_bench", 595.0, 622.4, E); on(s, "south/customs_gate", 647.0, 622.6, S);
    abs(s, "south/inn_name", 665.6, 625.12, S, B + 4.15); on(s, "south/inn_jug", 653.0, 622.8, S - 0.12); for (x, z, yaw) in [(651.6f32, 617.4f32, 0.4f32), (654.4, 613.6, 2.1), (663.6, 640.8, 1.2), (668.4, 641.2, 0.1), (673.0, 640.7, 2.6)] { on(s, "south/inn_table", x, z, yaw) }
}
/// The switch: `false` and the Long Barrel is gone; the stone rows, the second wagon and the boat stand where they stood before it.
pub const LONG_BARREL: bool = true;
/// The lengths of the Long Barrel, ten metres each, from the meadow down to the ship: mesh and fall per metre (the meshes have the same fall built in).
const BARREL: [(&str, f32); 17] = [("barrel_ease", 0.1), ("barrel_fall_hatch", 0.3), ("barrel_fall", 0.3), ("barrel_fall_hatch", 0.3), ("barrel_ease", 0.1), ("barrel_jam", 0.3), ("barrel_ease", 0.1), ("barrel_ease_hatch", 0.1), ("barrel_ease", 0.1),
    ("barrel_hatch", 0.0), ("barrel", 0.0), ("barrel_lid", 0.0), ("barrel_hatch", 0.0), ("barrel", 0.0), ("barrel_hatch", 0.0), ("barrel", 0.0), ("barrel", 0.0)];
/// Point of its floor `l` metres from the upper end, and the way it runs there. Two bends, so nobody looks along all of it.
fn barrel_at(l: f32) -> (Vec3, f32) {
    let (mut q, mut y, mut left) = (vec2(518.7, 592.0), 21.0f32, l); let way = |i: usize| if i < 9 { 0.0746f32 } else if i < 13 { -0.10 } else { 0.28 };
    for (i, (_, fall)) in BARREL.iter().enumerate() { let a = way(i); let d = if i + 1 == BARREL.len() { left } else { left.min(10.0) }; q += vec2(a.sin(), a.cos()) * d; y -= fall * d; left -= d; if left <= 0.0 { return (vec3(q.x, y, q.y), a) } }
    (vec3(q.x, y, q.y), way(16))
}
/// The oak gets redder towards the ship.
fn stained(l: f32) -> [u8; 3] { let r = |b: f32| (255.0 - b * (l / 170.0).clamp(0.0, 1.0)) as u8; [r(34.0), r(92.0), r(104.0)] }
/// It follows the land: 30 m of steep hill, a breath, a second drop, then level along the copper stacks to the stern of the ship.
fn long_barrel(s: &mut Site) {
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32, tint: [u8; 3]| { let c = s.c; s.put(m, x - c.x, z - c.y, yaw, Y::Abs(y), 1.0, tint) };
    for (i, (m, _)) in BARREL.iter().enumerate() { let (q, a) = barrel_at(5.0 + 10.0 * i as f32); abs(s, &format!("south/{m}"), q.x, q.z, a, q.y, stained(5.0 + 10.0 * i as f32)); s.p.clear.push((vec2(q.x, q.z), 7.5)) }
    for (l, a) in [(90.0f32, -0.013f32), (130.0, 0.09)] { let q = barrel_at(l).0; abs(s, "south/barrel_sleeve", q.x, q.z, a, q.y, stained(l)) }
    { let (q, a) = barrel_at(0.0); abs(s, "south/barrel_rim", q.x, q.z, a, q.y, WHITE); let (q, a) = barrel_at(170.0); abs(s, "south/barrel_rim", q.x, q.z, a + S, q.y, WHITE); }
    s.p.clear.push((vec2(511.6, 594.5), 5.0)); { let c = s.c; s.put("south/barrel_sign", 511.6 - c.x, 594.5 - c.y, N, Y::Ground, 1.0, WHITE) } abs(s, "south/barrel_stopper", 537.6, 759.4, N, Q, WHITE);
    for (l, side) in [(55.0f32, 0.6f32), (104.0, -0.6), (147.0, 0.6)] { let (q, a) = barrel_at(l); abs(s, "south/barrel_door", q.x + a.cos() * side, q.z - a.sin() * side, if side > 0.0 { a } else { a + S }, q.y, WHITE) }
    for (l0, l1, h) in [(-3.0f32, 29.0f32, -0.6f32), (9.0, 22.0, -0.8), (54.0, 67.0, -0.45), (80.0, 108.0, -0.9), (114.0, 139.0, -0.95)] {
        let mut pts = vec![]; let mut l = l0; while l < l1 { let q = if l < 0.0 { let (q, a) = barrel_at(0.0); q + vec3(a.sin(), 0.0, a.cos()) * l } else { barrel_at(l).0 }; pts.push((q.x, q.z)); l = if l < 90.0 && l1 > 90.0 { 90.0 } else if l < 130.0 && l1 > 130.0 { 130.0 } else { l1 } } let e = barrel_at(l1).0; pts.push((e.x, e.z));
        s.p.form_profile(&pts, &[(-5.9, 0.0), (-2.2, h), (2.2, h), (5.9, 0.0)], 4.0, 0.4) }
    for (l, side, kind) in [(3.0f32, -0.9f32, LootKind::Floor), (106.0, -0.8, LootKind::Floor), (167.0, 0.85, LootKind::Chest)] { let (q, a) = barrel_at(l); s.p.loot.push(LootAt { p: vec2(q.x + a.cos() * side, q.z - a.sin() * side), kind, yaw: a + S, y: Some(q.y + 0.04) }) }
}
