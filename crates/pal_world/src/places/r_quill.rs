//! Region `quill`: Quillhaven, Gritstone Cut, the moor, the bay. Area (x; z): 115..540; -950..-200. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//! Quillhaven is Underquill mirrored: x' = 300 - x, z' = z - 240 (`north` owns the drowned half and the table, `r_north::PLOTS`).
//! `region` calls the places as they stand today; `region_new` is the rebuild and is not live until the Island director switches it over.
//! Rebuilt so far: the street with its seven houses, plot 8, House 8 at the wrong address, the Promise and its crew, the felled lane, the Apprentice's Wall and the Growing Trail, the crew's things on the square, five small places to enter (shop, post office, boat shed, bathing huts, Moving Day).
use super::*;
use crate::out::Info;
use pal_core::math::Rng;
use std::f32::consts::PI;

/// Everything this region puts on the island today.
pub fn region(p: &mut Plan, seed: u64) {
    super::upland::quillhaven(p, seed);
    super::upland::gritstone(p, seed);
}
/// The rebuild, slice by slice. The old Quillhaven is gone from here on; the pit has its new floor and the Balance, not yet its machines.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) {
    pit(p, seed); street(p, seed); wrong_address(p, seed); promise(p, seed); haul_road(p); square(p); small_places(p, seed); moving_day(p); doorsteps(p); balance(p); stone_yard(p); benches(p); on_the_way(p); wrong_numbers(p); pairs(p); number_9(p, seed); cover(p); sale(p);
}

/// Glaze of house 8: the same on the empty door frame and on the house, so the eye joins them.
const GLAZE_8: u32 = 0x2F86A6;
/// Fixed plan of House 8: front door in the middle, no dormer where the number is painted.
const SEED_8: u64 = 8;
/// Twin spot of the Stay-Lit (`north` has it at -75, -387.5).
const PROMISE: Vec2 = vec2(375.0, -627.5);
/// Level of the street and of every ground floor on it.
const STREET: f32 = 20.0;
/// Half the width of its tar: a village street, so that 2.4 m of flags fit between the kerb and the garden fences.
const HALF: f32 = 2.9;
/// Door glaze of houses 1 to 7; each house has its own, as in the drowned street.
pub(super) const GLAZES: [u32; 7] = [0xE0A83A, 0x3C8F84, 0xD9604A, 0x35588F, 0x6E9A4A, 0x8A4F78, 0x59B3AE];
/// Houses with a third storey.
const THREE: [i32; 2] = [1, 6];
/// North-west corner of a plot (10 x 15 m) in Quillhaven, and whether its street lies to the west.
fn plot(n: i32) -> (Vec2, bool) { r_north::PLOTS.iter().find(|q| q.n == n).map_or((vec2(425.0, -695.0), true), |q| (vec2(300.0 - q.x - 10.0, q.z - 240.0), q.east)) }
fn put(p: &mut Plan, mesh: &str, at: Vec2, y: Y, yaw: f32, tint: [u8; 3]) { p.props.push(Prop { mesh: mesh.into(), p: at, y, yaw, scale: 1.0, tint, r: 0.0 }) }

/// Which way a piece of furniture looks: to the street, away from it, north, south.
#[derive(Clone, Copy)]
enum L { St, Bk, No, So }
/// Furniture by hand: mesh, metres from the street wall, metres from the north end, storey, direction, tint.
type Piece = (&'static str, f32, f32, i32, L, u32);
const C: u32 = 0xFFFFFF;

/// One dry house: the drowned one as it was before anything broke. Ground floor letter for letter from the table; upstairs, where the drowned house has lost a window, this one still has it.
fn house(p: &mut Plan, q: &r_north::Plot) {
    let (nw, west) = plot(q.n); let (x0, z0, x1, z1) = (nw.x, nw.y, nw.x + 10., nw.y + 15.); let t = if q.n == 4 { WHITE } else { mesh::rgb(q.tint) }; // 4 has been painted once more than its twin
    let storeys = if THREE.contains(&q.n) { 3 } else { 2 }; let top = STREET + 4. * storeys as f32;
    let kit = |s: &str| format!("kit/brick/{s}"); let fin = ["", ".b", ".c", ".d"][q.finish as usize & 3]; let wall = |s: &str| format!("kit/brick/{s}{fin}");
    let part = |c: char| match c { 'w' | 'd' | 'o' | 'h' => "wall_window", _ => "wall" }; let low = |c: char| match c { 'w' => "wall_window", 'd' => "wall_door", _ => "wall" };
    let ((xs, ys), (xb, yb)) = if west { ((x0, W), (x1, E)) } else { ((x1, E), (x0, W)) }; let bridge = |k: usize, s: i32, x: f32| s == 1 && x == 402.5 && (q.n == 6 && k == 1 || q.n == 7 && k == 0);
    for s in 0..storeys { let y = Y::Abs(STREET + 4. * s as f32); let pat = if s == 0 { &r_north::DOWN } else { &q.up };
        for (k, (x, yaw)) in [(xs, ys), (xb, yb)].into_iter().enumerate() { for (i, c) in pat[k].chars().enumerate() { let m = if s == 0 { low(c) } else if k == 0 { "wall_window" } else { part(c) }; put(p, &wall(m), vec2(x, z0 + 2.5 + 5. * i as f32), y, yaw, t) } }
        for (k, (z, yaw)) in [(z1, S), (z0, N)].into_iter().enumerate() { for (i, c) in pat[k + 2].chars().enumerate() { let x = x1 - 2.5 - 5. * i as f32; let m = if bridge(k, s, x) { "wall_door" } else if s == 0 { low(c) } else if s == 2 { "wall_window" } else { part(c) }; put(p, &wall(m), vec2(x, z), y, yaw, t) } }
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] { put(p, &kit("corner"), vec2(x, z), y, 0., t) } }
    // floors and stairs as in the twin: back row, first flight from the south end climbing north, second from the north end climbing south
    let sx = if west { x1 - 2.5 } else { x0 + 2.5 }; for i in 0..2 { for j in 0..3 { let c = vec2(x0 + 2.5 + 5. * i as f32, z0 + 2.5 + 5. * j as f32); put(p, &kit("foundation"), c, Y::Abs(STREET), 0., WHITE); for s in 0..=storeys { let well = c.x == sx && (s == 1 && j == 2 || s == 2 && storeys == 3 && j == 0); put(p, &kit(if well { "floor_stairwell" } else { "floor" }), c, Y::Abs(STREET + 4. * s as f32), if well && s == 2 { S } else { 0. }, WHITE) } } }
    put(p, &kit("stairs"), vec2(sx, z1 - 2.5), Y::Abs(STREET), 0., WHITE); if storeys == 3 { put(p, &kit("stairs"), vec2(sx, z0 + 2.5), Y::Abs(STREET + 4.), S, WHITE) }
    // orange tiles, whatever colour the walls are
    for j in 0..3 { let z = z0 + 2.5 + 5. * j as f32; for (x, yaw) in [(x0 + 2.5, W), (x1 - 2.5, E)] { put(p, &kit("roof_slope"), vec2(x, z), Y::Abs(top), yaw, WHITE) } put(p, &kit("roof_ridge"), vec2(x0 + 5., z), Y::Abs(top + 2.5), W, WHITE) }
    for (z, yaw, a, b) in [(z0, N, "gable_l", "gable_r"), (z1, S, "gable_r", "gable_l")] { put(p, &wall(a), vec2(x0 + 2.5, z), Y::Abs(top), yaw, t); put(p, &wall(b), vec2(x1 - 2.5, z), Y::Abs(top), yaw, t) }
    put(p, &kit("chimney"), vec2(x0 + 5. + if west { 1.35 } else { -1.35 }, z0 + r_north::HEARTH.y), Y::Abs(top + 1.6), W, WHITE);
    // the number on the roof faces the street, the plate hangs on the solid part of the south gable, never over a window
    let g = mesh::rgb(GLAZES[(q.n - 1).clamp(0, 6) as usize]); put(p, &format!("quill/roof_{}", q.n), vec2(if west { x0 + 2.5 } else { x1 - 2.5 }, z0 + 7.5), Y::Abs(top + 1.56), ys, WHITE);
    let nx = q.up[2].find('W').map_or(if west { x0 + 2.5 } else { x1 - 2.5 }, |i| x1 - 2.5 - 5. * i as f32); put(p, &format!("north/no_{}", q.n), vec2(nx, z1 + 0.14), Y::Abs(STREET + 5.6), S, WHITE);
    put(p, "quill/surround", vec2(xs, z0 + 7.5), Y::Abs(STREET), ys, g);
    put(p, "kit/brick/win_curtain_wall_window_ns", vec2(xs, z0 + 7.5), Y::Abs(STREET + 4.), ys, g); // the curtain over the front door has the colour of the door, here and under water
    // inner walls: a door in the module by the street, a wall or the open landing behind it
    for &(s, v, pat) in rooms(q.n) { for (i, c) in pat.chars().enumerate() { let u = 2.5 + 5. * i as f32; let m = match c { 'd' => "inner_door", 'i' => "inner_wall", _ => continue }; put(p, &kit(m), vec2(if west { x0 + u } else { x1 - u }, z0 + v), Y::Abs(STREET + 4. * s as f32), 0., WHITE) } }
    for &(m, u, v, s, l, tint) in inside(q.n) { let x = if west { x0 + u } else { x1 - u }; let yaw = match l { L::St => ys, L::Bk => yb, L::No => N, L::So => S }; put(p, &format!("clutter/{m}"), vec2(x, z0 + v), Y::Abs(STREET + 4. * s as f32 + 0.01), yaw, mesh::rgb(tint)) }
    // loot: one thing by the hearth, one by the front windows, ammunition under the stairs, the chest at the very top
    let at = |u: f32, v: f32| vec2(if west { x0 + u } else { x1 - u }, z0 + v); let last = storeys - 1; let mut l = |c: Vec2, kind, s: i32| p.loot.push(LootAt { p: c, kind, yaw: ys, y: Some(STREET + 4. * s as f32) });
    if q.n == 5 { l(at(4.3, 4.1), LootKind::Floor, 1) } // beside the table with the kettle: the one hiding place that exists in both towns
    l(at(8.2, 6.2), LootKind::Floor, 0); l(at(2.2, 13.2), LootKind::Floor, 0); l(at(4.6, 8.8), LootKind::Floor, 1); l(at(2.4, 1.6), LootKind::Floor, last); l(at(1.2, 8.7), LootKind::AmmoBox, last); l(at(5.2, 13.9), LootKind::Chest, last);
}
/// Inner walls by house: storey, metres from the north end, panels from the street to the back (d door, i wall, . open).
fn rooms(n: i32) -> &'static [(i32, f32, &'static str)] { match n { 1 => &[(0, 10., "di"), (1, 10., "d.")], 2..=7 => &[(0, 5., "di"), (1, 10., "d.")], _ => &[] } }
/// Every house was delivered; not every delivery went well.
fn inside(n: i32) -> &'static [Piece] {
    use L::*;
    match n {
        // 1: moved in, unpacked, proud of it. The top floor is one chair at the window that looks at the tower
        1 => &[("stove", 9.4, 7.5, 0, St, C), ("sink", 9.5, 6.3, 0, St, C), ("counter", 9.5, 5.0, 0, St, 0xE0A83A), ("fridge", 9.4, 3.6, 0, St, C), ("table", 6.2, 2.6, 0, No, C), ("chair", 6.2, 1.8, 0, So, 0xE0A83A), ("chair", 6.2, 3.4, 0, No, 0xE0A83A), ("sofa", 3.6, 12.2, 0, So, 0x2F6E88), ("rug", 3.6, 13.3, 0, No, 0xE0A83A), ("floor_lamp", 0.7, 14.3, 0, Bk, C),
            ("bed", 1.4, 5.2, 1, Bk, 0xE0A83A), ("cabinet", 0.6, 8.8, 1, Bk, C), ("bookshelf", 4.2, 14.6, 1, No, C), ("rug", 3.4, 7.4, 1, No, 0xD9604A), ("chair", 1.5, 7.4, 2, St, 0xE0A83A), ("floor_lamp", 0.7, 8.6, 2, Bk, C)],
        // 2: nothing unpacked but the armchair and the lamp
        2 => &[("crate_stack", 9.0, 1.2, 0, St, C), ("crate_wood", 7.4, 1.0, 0, St, C), ("crate_stack", 2.2, 0.9, 0, So, C), ("crate_wood", 1.0, 2.4, 0, Bk, C), ("armchair", 3.4, 11.6, 0, Bk, 0x3C8F84), ("floor_lamp", 2.4, 12.4, 0, Bk, C), ("crate_wood", 4.4, 13.6, 0, No, C), ("pallet", 8.8, 3.6, 0, St, C), ("stove", 9.4, 7.5, 0, St, C),
            ("crate_stack", 1.0, 3.0, 1, Bk, C), ("crate_stack", 8.9, 4.0, 1, Bk, C), ("crate_wood", 7.2, 1.0, 1, So, C), ("crate_wood", 2.8, 0.9, 1, So, C), ("bed", 1.3, 12.6, 1, Bk, 0x3C8F84)],
        // 3: the movers put everything into the first room they found
        3 => &[("sofa", 0.8, 3.0, 0, Bk, 0xD9604A), ("bed", 3.2, 1.4, 0, So, 0xD9604A), ("bathtub", 5.4, 1.2, 0, So, C), ("cabinet", 7.0, 0.6, 0, So, C), ("fridge", 8.2, 0.7, 0, So, C), ("table", 5.0, 3.6, 0, So, C), ("bookshelf", 9.6, 2.6, 0, St, C), ("toilet", 7.6, 3.4, 0, St, C), ("tv_stand", 6.0, 4.5, 0, No, C), ("desk", 9.4, 4.2, 0, St, C), ("stove", 9.4, 7.5, 0, St, C),
            ("chair", 5.0, 5.0, 1, St, C)],
        // 4: the Overkeen Limewasher lives here. Everything that can be carried stands on the lawn behind the house; what stayed inside is white
        4 => &[("stove", 9.4, 7.5, 0, St, 0xF6F2E6), ("barrel", 4.6, 13.0, 0, St, 0xF6F2E6), ("barrel", 3.9, 13.6, 0, St, 0xF6F2E6), ("chair", 5.6, 2.6, 0, Bk, 0xF6F2E6), ("barrel", 6.4, 2.2, 0, St, 0xF6F2E6), ("crate_wood", 1.0, 1.0, 0, Bk, 0xF6F2E6),
            ("barrel", 1.2, 2.2, 1, Bk, 0xF6F2E6), ("chair", 2.2, 2.6, 1, Bk, 0xF6F2E6), ("crate_stack", 9.0, 3.4, 1, St, 0xF6F2E6)],
        // 5: delivered the wrong way up: beds below, kitchen above
        5 => &[("bed", 1.4, 1.2, 0, Bk, 0x6E9A4A), ("bed", 1.4, 3.3, 0, Bk, 0x6E9A4A), ("cabinet", 9.6, 1.4, 0, St, C), ("bathtub", 8.8, 3.6, 0, St, C), ("rug", 4.4, 3.2, 0, So, 0x6E9A4A), ("floor_lamp", 0.7, 13.6, 0, Bk, C), ("stove", 9.4, 7.5, 0, St, C),
            ("fridge", 9.4, 1.2, 1, St, C), ("counter", 9.5, 2.8, 1, St, 0x6E9A4A), ("sink", 9.5, 4.2, 1, St, C), ("stove", 9.4, 5.5, 1, St, C), ("table", 4.0, 3.0, 1, So, C), ("chair", 4.0, 2.1, 1, So, C), ("sofa", 2.4, 13.9, 1, No, 0x6E9A4A)],
        // 6 and 7: two cooks, two kitchens on the same height, one plank way between them
        6 => &[("bed", 1.4, 12.6, 0, Bk, 0x8A4F78), ("cabinet", 9.6, 3.4, 0, St, C), ("stove", 9.4, 7.5, 0, St, C), ("sofa", 3.4, 0.9, 0, So, 0x8A4F78), ("rug", 3.4, 2.3, 0, So, 0xE0C9A0), ("bookshelf", 0.6, 3.4, 0, Bk, C),
            ("counter", 0.6, 2.0, 1, Bk, 0x8A4F78), ("counter", 0.6, 3.7, 1, Bk, 0x8A4F78), ("fridge", 0.6, 5.2, 1, Bk, C), ("table", 3.4, 7.6, 1, St, C), ("chair", 3.4, 6.7, 1, So, C), ("barrel", 0.8, 13.9, 1, Bk, C), ("bed", 1.4, 4.0, 2, Bk, 0x8A4F78), ("desk", 9.5, 7.6, 2, St, C)],
        7 => &[("sofa", 3.4, 0.9, 0, So, 0x59B3AE), ("tv_stand", 5.0, 4.5, 0, No, C), ("stove", 9.4, 7.5, 0, St, C), ("bed", 9.0, 2.6, 0, St, 0x59B3AE), ("table", 3.0, 12.8, 0, So, C),
            ("counter", 0.6, 12.8, 1, Bk, 0x59B3AE), ("counter", 0.6, 11.1, 1, Bk, 0x59B3AE), ("stove", 0.6, 8.9, 1, Bk, C), ("sink", 0.6, 5.0, 1, Bk, C), ("fridge", 9.4, 8.6, 1, St, C), ("table", 3.6, 4.4, 1, So, C), ("chair", 3.6, 3.5, 1, So, C), ("bed", 9.0, 2.4, 1, St, 0x59B3AE)],
        _ => &[],
    }
}

/// Seven houses on both sides of 20 m of street, the square that is open toward the tower, and the end where the paving simply stops.
fn street(p: &mut Plan, seed: u64) {
    p.claim("quill", vec2(385., -706.), vec2(446., -588.), false);
    { let mut s = Site::new(p, "Quillhaven", 415., -650., STREET, 74., true, seed); s.pad(0., 2., 23., 55., 14.); }
    let road = |p: &mut Plan, pts: Vec<Vec2>, half: f32, cover: Cover, name: &str| p.roads.push(Road { pts, half, cover, pins: vec![], bridges: vec![], street: true, name: name.into() });
    road(p, vec![vec2(388., -599.), vec2(399., -594.), vec2(411., -594.5), vec2(415., -601.), vec2(415., -679.)], HALF, Cover::Asphalt, "Quillhaven street"); road(p, vec![vec2(415., -676.), vec2(415., -701.)], HALF, Cover::Gravel, "Quillhaven street end");
    footways(p);
    // the old town reached 135 m further east and the array road ended in it: this piece brings it to the mouth of the street
    p.roads.push(Road { pts: vec![vec2(552., -600.), vec2(530., -599.), vec2(495., -593.), vec2(450., -588.), vec2(424., -588.5), vec2(411., -594.5)], half: 3.4, cover: Cover::Asphalt, pins: vec![], bridges: vec![], street: false, name: "east road".into() });
    p.paves.push(Pave { lo: vec2(387., -659.), hi: vec2(410., -616.), cover: Cover::Gravel }); // the square
    for q in r_north::PLOTS.iter().filter(|q| q.n < 8) { house(p, q); let (nw, west) = plot(q.n); let (a, b) = if west { (419., nw.x) } else { (nw.x + 10., 411.) }; p.paves.push(Pave { lo: vec2(a, nw.y + 6.4), hi: vec2(b, nw.y + 8.6), cover: Cover::Gravel });
        // front garden: a limewashed fence, a box of flowers under each window
        let x = if west { 420.4 } else { 409.6 }; for z in [1.0, 3.5, 11.5, 14.0] { put(p, "clutter/fence_picket", vec2(x, nw.y + z), Y::Ground, W, WHITE) }
        for z in [-0.2, 15.2] { for o in [1.3, 3.75] { put(p, "clutter/fence_picket", vec2(if west { x + o } else { x - o }, nw.y + z), Y::Ground, N, WHITE) } } // and back to the wall of the house
        for z in [2.6, 12.4] { put(p, "clutter/planter", vec2(if west { nw.x - 0.75 } else { nw.x + 10.75 }, nw.y + z), Y::Ground, if west { W } else { E }, mesh::rgb(GLAZES[(q.n - 1).clamp(0, 6) as usize])) } }
    put(p, "quill/kitchen_bridge", vec2(402.5, -677.5), Y::Abs(STREET + 4.), 0., mesh::rgb(0x59B3AE));
    for (x, z, a) in [(410.2, -607., E), (419.8, -634.8, W), (410.2, -660., E), (419.8, -677.5, W), (410.2, -618., E)] { put(p, "clutter/lamp_post", vec2(x, z), Y::Ground, a, WHITE) }
    // the square: benches in a half circle, all turned to a tower that is not finished
    for (x, z, a) in [(401., -622., W + 0.35), (402.5, -627.5, W), (401., -633., W - 0.35)] { put(p, "clutter/bench", vec2(x, z), Y::Ground, a, WHITE) } for (x, z) in [(404.5, -624.5), (404.5, -630.5)] { put(p, "clutter/planter", vec2(x, z), Y::Ground, W, mesh::rgb(0xE0A83A)) }
    put(p, "clutter/market_stall", vec2(395., -651.5), Y::Ground, N, mesh::rgb(0xD9604A)); put(p, "clutter/well", vec2(404., -646.), Y::Ground, 0.4, WHITE); put(p, "clutter/crate_wood", vec2(398.2, -652.2), Y::Ground, 0.3, WHITE); for z in [-656.5] { put(p, "nature/birch_b", vec2(389.5, z), Y::Ground, z, WHITE) }
    // number 4: white fence, white bench, white barrel, half a white cart
    put(p, "clutter/bench", vec2(421.8, -644.2), Y::Ground, W, mesh::rgb(0xF6F2E6)); put(p, "clutter/barrel", vec2(422.6, -651.), Y::Ground, 0., mesh::rgb(0xF6F2E6)); put(p, "clutter/hand_cart", vec2(421.9, -657.6), Y::Ground, 0.25, mesh::rgb(0xF6F2E6));
    for (m, x, z, a) in [("washing_line", 430., -617.6, 0.), ("wheelbarrow_loaded", 418.7, -618.4, 0.9), ("bicycle", 411.8, -664.2, 0.1), ("van", 416.7, -626., N), ("mailbox", 419.6, -600.8, W)] { put(p, &format!("clutter/{m}"), vec2(x, z), Y::Ground, a, WHITE) }
    for (x, z) in [(410.2, -612.6), (419.8, -628.), (419.8, -648.), (410.2, -653.), (419.8, -669.)] { put(p, "nature/birch_young", vec2(x, z), Y::Ground, z, WHITE) } // the street's own trees, planted this spring
    // the paving simply stops at plot 8; nothing stands there, so that the door keeps its quiet
    for (x, z, k) in [(415., -634., LootKind::Floor), (396., -646., LootKind::Floor), (398., -654.2, LootKind::Chest), (413., -671., LootKind::Floor), (430., -637.5, LootKind::AmmoBox)] { p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: None }) }
}

/// Flags on both sides, kerb to garden fence. Laid here by hand: `place::footways` leaves claimed ground alone and looks for buildings of the plan, and these houses are kit walls.
fn footways(p: &mut Plan) {
    let kerb = HALF + 0.05; let level = Y::Abs(STREET - 0.095);
    p.paves.push(Pave { lo: vec2(415.0 - kerb, -676.0), hi: vec2(415.0 + kerb, -602.0), cover: Cover::Asphalt }); // the tar reaches the kerb stones on both sides
    for i in 0..15 { let z = -603.5 - 5.0 * i as f32; for (side, yaw) in [(1.0f32, E), (-1.0, W)] { put(p, if (i + (side > 0.0) as i32) % 2 == 0 { "world/pavement_a" } else { "world/pavement_b" }, vec2(415.0 + side * kerb, z), level, yaw, WHITE) } }
    for side in [1.0f32, -1.0] { let (a, b) = (415.0 + side * (kerb + 0.1), 415.0 + side * (kerb + 2.4)); p.looks.push(Look { lo: vec2(a.min(b), -676.0), hi: vec2(a.max(b), -601.0), fade: 0.3, tint: [1.0; 3], grass: 0.0 }) }
}

/// Plot 8 has a door and no house; House 8 has everything but the right address. Seen through the one, the other stands alone on its cliff.
fn wrong_address(p: &mut Plan, seed: u64) {
    let glaze = mesh::rgb(GLAZE_8); let (nw, _) = plot(8); let door = nw + vec2(0.0, 7.5);
    p.claim("quill", vec2(352., -764.), vec2(394., -708.), true); p.claim("quill", door - vec2(13., 19.), door + vec2(21., 13.), false);
    { let mut s = Site::new(p, "House 8", 370., -725., 24., 26., false, seed); s.pad(0., -2.5, 10., 11., 11.);
        let i = s.bld(0., -2.5, 3, Bld::new("brick", Use::House, 3, 2, 2, Roof::Gable).finish(1).loot(1.8)); s.p.blds[i].seed = SEED_8; }
    put(p, "quill/surround", vec2(375., -727.5), Y::Abs(24.0), E, glaze); put(p, "quill/roof_8", vec2(372.5, -727.5), Y::Abs(33.56), E, WHITE);
    { let mut s = Site::new(p, "Plot 8", nw.x + 5., nw.y + 5., STREET, 14., false, seed); s.pad(0., 2.5, 9., 11., 12.); }
    put(p, "quill/door_8", door, Y::Ground, W, glaze);
    p.looks.push(Look { lo: nw - vec2(0.5, 0.), hi: nw + vec2(10., 15.), fade: 1.0, tint: [1.0, 0.97, 0.9], grass: 0.0 });
    p.paves.push(Pave { lo: nw + vec2(0.2, 0.2), hi: nw + vec2(9.8, 14.8), cover: Cover::Sand });
    // what waits to be carried in
    for (x, z, a, up) in [(-3.2, 5.6, 0.1, 0), (-4.6, 5.9, -0.06, 0), (-3.9, 5.7, 0.2, 1), (-3.3, 7.2, 1.5, 0)] { put(p, "quill/brick_cube", door + vec2(x, z), Y::Up(up as f32 * 1.21), a, WHITE) }
    // an armchair sits where the window will be, facing the door: sit behind it and the house appears in the frame
    put(p, "clutter/rug", door + vec2(3.6, 3.4), Y::Ground, W - 0.3, mesh::rgb(0xD9704A)); put(p, "clutter/armchair", door + vec2(3.4, 3.7), Y::Up(0.02), W - 0.35, mesh::rgb(0xE0A83A));
    // the way the house went: straight on where the street should have turned
    p.roads.push(Road { pts: vec![vec2(415., -690.), vec2(406., -699.), vec2(394., -712.), vec2(383., -724.), vec2(377., -727.5)], half: 1.9, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "house 8 track".into() });
    for i in 0..=9 { p.clear.push((vec2(421., -690.).lerp(vec2(378., -725.), i as f32 / 9.0), 9.0)) }
    // birches hold the view from both sides; nothing else stands on that horizon
    for (i, (x, z)) in [(396.5, -693.5), (389., -699.5), (381.5, -705.), (404.5, -718.5), (397.5, -726.), (391., -733.5)].into_iter().enumerate() { put(p, if i % 2 == 0 { "nature/birch_a" } else { "nature/birch_b" }, vec2(x, z), Y::Ground, i as f32 * 1.7, WHITE) }
    put(p, "quill/removal_cart", vec2(385.5, -716.5), Y::Tilt, -0.75, glaze);
    p.loot.push(LootAt { p: door + vec2(6.0, -3.0), kind: LootKind::Floor, yaw: 0.0, y: None });
}

/// The tower they still mean to build: bare timber, no brick, no fire. At its foot the place where the ribs are cut.
fn promise(p: &mut Plan, seed: u64) {
    p.claim("quill", vec2(356., -648.), vec2(388., -606.), false); { let mut s = Site::new(p, "The Promise", 375., -630., STREET, 16., false, seed); s.pad(-2., 2.5, 12.5, 17.5, 9.); }
    put(p, "quill/promise_tower", PROMISE, Y::Ground, 0.0, WHITE);
    // two gaps in the trees: down the north road, and the lane where the birches for the tower were felled, open to the pit's west rim
    for i in 0..=14 { p.clear.push((vec2(160., -470.).lerp(PROMISE, 0.12 + 0.06 * i as f32), 10.0)) }
    let rim = vec2(150., -372.); for i in 0..=20 { let t = i as f32 / 20.0; p.clear.push((rim.lerp(PROMISE, 0.03 + 0.93 * t), 17.0)) }
    // the stumps say what the lane is for: denser toward the tower, each with the blue ring its rib still wears
    let mut g = Rng::new(0x5158); let d = (PROMISE - rim).normalize(); let side = vec2(-d.y, d.x); let len = PROMISE.distance(rim); let segs = p_roads(p); let road = |q: Vec2| segs.iter().any(|w| seg(q, w.0, w.1) < w.2 + 2.2);
    let mut at = vec![]; for i in 0..64 { let u = (i as f32 + g.range(0.1, 0.9)) / 64.0; let q = rim + d * (22.0 + (len - 46.0) * u.powf(0.72)) + side * g.range(-15.0, 15.0); if !road(q) && !inside_pit(q) { at.push((q, g.range(0.0, 6.2), g.range(1.05, 1.6))) } }
    for (q, a, s) in &at { p.props.push(Prop { mesh: "quill/birch_stump".into(), p: *q, y: Y::Ground, yaw: *a, scale: *s, tint: WHITE, r: 0.0 }) }
    // the first ones stand by the road, where the picture of the lane is made
    for (s, o, k) in [(38.0f32, 15.0f32, 1.5f32), (46.0, 13.0, 1.3), (50.0, 18.5, 1.6), (63.0, 14.5, 1.35), (68.0, 11.0, 1.5), (72.0, 17.0, 1.25), (88.0, 12.5, 1.6), (92.0, 8.6, 1.3), (97.0, 14.0, 1.45), (103.0, 10.0, 1.3)] { p.props.push(Prop { mesh: "quill/birch_stump".into(), p: vec2(160., -470.) + vec2(0.832, -0.555) * s + vec2(0.555, 0.832) * o, y: Y::Ground, yaw: s, scale: k, tint: WHITE, r: 0.0 }) }
    put(p, "clutter/log_pile", vec2(212.6, -478.6), Y::Tilt, 0.3, WHITE); put(p, "clutter/log_pile", vec2(214.9, -479.7), Y::Tilt, 0.45, WHITE);
    // trunks not yet fetched
    for (i, u) in [0.42f32, 0.55, 0.66, 0.74, 0.82].into_iter().enumerate() { let q = rim + d * len * u + side * [9.0, -8.0, 7.0, -10.0, 8.5][i]; if !road(q) { put(p, "clutter/log_pile", q, Y::Tilt, 0.6 + i as f32, WHITE) } }
    // the crew's place, north-west of the foot, where the lane and the road arrive: bench, stacks, tent, coil, and tea on a stump
    for (m, x, z, a) in [("quill/hewing_bench", 364.5, -613.5, 0.35), ("quill/hewing_bench", 370.5, -611.8, 0.1), ("clutter/log_pile", 361.2, -618.4, 1.4), ("clutter/log_pile", 361.0, -621.0, 1.5), ("clutter/tent", 363.6, -640.5, E - 0.3), ("clutter/tent", 368.4, -643.6, E + 0.5), ("clutter/table", 366.6, -635.6, 0.4), ("quill/kettle", 366.4, -635.5, 1.0), ("clutter/chair", 365.4, -635.2, E + 0.2), ("clutter/barrel", 370.0, -616.2, 0.0), ("clutter/crate_wood", 371.4, -615.6, 0.5), ("clutter/hand_cart", 377.5, -613.0, 1.9)] {
        put(p, m, vec2(x, z), if m.ends_with("kettle") { Y::Up(0.77) } else { Y::Ground }, a, if m.ends_with("tent") { mesh::rgb(0xF1E3C4) } else { WHITE }) }
    // trodden and full of shavings: the bench, the way in, the floor of the tower
    for (lo, hi) in [(vec2(359.6, -622.6), vec2(375., -608.6)), (vec2(366.6, -637.), vec2(385., -618.))] { p.paves.push(Pave { lo, hi, cover: Cover::Dirt }) }
    p.loot.push(LootAt { p: PROMISE, kind: LootKind::Chest, yaw: 0.0, y: Some(19.9 + 16.0) }); // deck height: region_quill::PROMISE_DECK
    p.loot.push(LootAt { p: vec2(367., -611.), kind: LootKind::Floor, yaw: 0.0, y: None }); p.loot.push(LootAt { p: vec2(366., -642.), kind: LootKind::AmmoBox, yaw: 0.0, y: None });
}
/// Segments of the roads planned so far near the lane, with their half width.
fn p_roads(p: &Plan) -> Vec<(Vec2, Vec2, f32)> { p.roads.iter().flat_map(|r| r.pts.windows(2).map(|w| (w[0], w[1], r.half)).collect::<Vec<_>>()).collect() }
fn seg(q: Vec2, a: Vec2, b: Vec2) -> f32 { let d = b - a; q.distance(a + d * ((q - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0)) }
/// The old pit's flat middle, until its rebuild.
fn inside_pit(q: Vec2) -> bool { (q - vec2(235., -380.)).abs().cmplt(vec2(44., 40.)).all() }

/// The north road between the keeper's walk and the town. Left: the Apprentice's Wall. Right: the felled lane and two of the seven things with a wrong number.
fn haul_road(p: &mut Plan) {
    let (a, b) = (vec2(160., -470.), vec2(250., -530.)); let d = (b - a).normalize(); let left = vec2(d.y, -d.x); let yaw = (-d.y).atan2(d.x);
    p.claim("quill", a + left * 7.0 - 1.0, a + left * 7.0 + 1.0, false);
    for i in 0..26 { if i % 9 == 7 { continue } let q = a + d * (3.0 + 4.0 * i as f32) + left * 7.2; let loose = i == 19; put(p, if loose { "quill/bond_loose" } else if i % 2 == 0 { "quill/bond_a" } else { "quill/bond_b" }, q, Y::Ground, if i % 4 < 2 || loose { yaw + PI } else { yaw }, WHITE); p.clear.push((q, 3.2)) }
    p.loot.push(LootAt { p: a + d * 80.0 + left * 8.8, kind: LootKind::Chest, yaw, y: None });
    // worn by everyone who came to look at the cart
    { let q = |s: f32, o: f32| { let v = a + d * s - left * o; (v.x, v.y) }; way(p, &[q(-1.0, 2.6), q(6.0, 4.2), q(15.0, 4.4), q(30.0, 4.2), q(60.0, 5.6), q(74.0, 7.2), q(81.0, 7.0), q(89.0, 3.4)], 0.6); }
    for (m, s, o, turn, up) in [("clutter/milestone", 2.0, 5.2, 0.4, 0.0), ("quill/teaspoon", 2.0, 5.2, 0.7, 0.87)] { let q = a + d * s - left * o; put(p, m, q, if up > 0.0 { Y::Up(up) } else { Y::Tilt }, yaw + PI * 0.5 + turn, WHITE); p.clear.push((q, 5.0)) }
}

/// The pit floor: hall, office and cabin along the sides, the crane by the road, and a free view from the entrance to the Balance.
fn pit(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Gritstone Cut", 235., -380., 8., 95., true, seed); let amber = 0xF0A92E;
    s.pad_y(0., 0., 30., 24., 6., 8.); s.pad_y(-99., 12., 14., 20., 14., 28.); s.pave(-29., -23., 29., 23., Cover::Gravel); s.put("crane", 21., 12., -0.5, Y::Ground, 0.95, WHITE);
    s.bld(-25., -8., 3, Bld::new("industrial", Use::Garage, 4, 2, 2, Roof::Gable).hall(1).tint(0xFFD8A8)); s.bld(23., -13., 1, Bld::new("industrial", Use::Office, 3, 2, 2, Roof::Flat).roof_access().accent(amber)); s.bld(-20., 17., 3, Bld::new("cabin", Use::Cabin, 3, 2, 1, Roof::Gable)); s.bld(-101., 6., 1, Bld::new("brick", Use::Garage, 3, 3, 2, Roof::Gable).accent(amber)); s.bld(-100., 24., 1, Bld::new("suburb", Use::House, 2, 2, 1, Roof::Gable).tint(0xF1EADA));
    s.tint("tractor", 8., 14., 2.2, mesh::rgb(amber)); s.tint("car_pickup", -8., 21., 0.2, mesh::rgb(0xD9604A)); s.stores(12., -8.); s.stores(26., 22.); s.loot(LootKind::Chest, 28., 19., W); s.loot(LootKind::Floor, 0., -16., 0.);
    // the sorting row: from a fist to more than a man, each beside its marker stone. Whoever sorted them could not stop
    for i in 0..9 { let k = i as f32; let size = 0.12 * 1.42f32.powf(k); let x = 2.5 + 0.5 * k + 0.42 * (1.42f32.powf(k) - 1.0); let m = ["rock_m_a", "rock_m_b"][i % 2]; s.put(&format!("nature/{m}"), x, 5.0, 0.7 * k, Y::Ground, size, WHITE); if i % 2 == 0 { s.put("milestone", x, 5.6 + size * 1.3, 0., Y::Ground, 0.7, WHITE) } }
}
/// The Balance on the north face of the pit: foot of the line, its slope as in `region_quill` (RUN 46, RISE 20.4), the lower wagon's deck.
const FOOT: Vec2 = vec2(235.0, -408.5);
const PIT: f32 = 7.9;
const SLOPE: f32 = 20.4 / 46.0;
const WAGON: f32 = PIT + 0.4 + 2.6 * SLOPE + 1.63;
fn balance(p: &mut Plan) {
    put(p, "quill/balance_track", FOOT, Y::Abs(PIT + 0.15), 0.0, WHITE); for i in 0..9 { p.clear.push((FOOT - vec2(-1.0, 6.0 * i as f32), 9.0)) }
    for (x, d) in [(1.9f32, 2.6f32), (-1.9, 40.0)] { put(p, "quill/balance_wagon", FOOT + vec2(x, -d), Y::Abs(PIT + 0.4 + d * SLOPE), 0.0, WHITE) }
    put(p, "quill/cut_block", FOOT + vec2(-1.9, -40.0), Y::Abs(PIT + 0.4 + 40.0 * SLOPE + 1.62), 0.0, WHITE);
    put(p, "clutter/crate_wood", FOOT + vec2(1.9, 0.6), Y::Ground, 0.1, WHITE);
}
/// The yard before the Balance: the wire saw stands across the track to the lower wagon, every house has its row of stones, and the last row is made of what the others left.
fn stone_yard(p: &mut Plan) {
    let track = FOOT.x + 1.9; for i in 0..6 { let z = -404.7 + 5.0 * i as f32; put(p, "quill/rail_run", vec2(track, z), Y::Abs(PIT + 0.02), 0.0, WHITE) }
    put(p, "quill/wire_saw", vec2(track, -388.0), Y::Abs(PIT + 0.05), S, WHITE);
    // (x of the row, z of its southern stone, numbers from south to north, a second layer on how many)
    for (x, z0, row, high) in [(219.4, -386.8, "222", 1), (223.8, -385.4, "555", 0), (228.2, -387.6, "66", 2), (242.8, -383.0, "8147", 0)] {
        for (i, n) in row.chars().enumerate() { let q = vec2(x, z0 - 3.5 * i as f32); let turn = 0.05 * ((i * 7 + x as usize) % 5) as f32 - 0.1; put(p, &format!("quill/stone_{n}"), q, Y::Ground, S + turn, WHITE); if i < high { put(p, &format!("quill/stone_{n}"), q, Y::Abs(PIT + 1.6), S - turn, WHITE) } } }
    p.loot.push(LootAt { p: vec2(244.9, -393.4), kind: LootKind::Chest, yaw: W, y: None }); // behind the row with the wrong numbers
    for (m, x, z, a) in [("slab_rack", 231.4, -379.6, 0.2), ("slab_rack", 230.0, -364.6, 1.35), ("stone_sledge", 246.6, -368.8, 2.2), ("stone_spill", 228.6, -352.2, 0.7), ("stone_sledge", 241.6, -355.4, S - 0.2)] { put(p, &format!("quill/{m}"), vec2(x, z), Y::Ground, a, WHITE) }
}
/// Distance from the pit's middle at which bench `n` (1 to 4) is flat, looking along `a` (0 = north, positive = east). Mirrors `terrain::quarry_h`: 4 m of rise on the first 2.6 of every 9 m, with its slow and its fast wobble.
fn bench_at(n: i32, a: f32) -> Vec2 {
    let (c, dir) = (vec2(235.0, -380.0), vec2(a.sin(), -a.cos())); let want = 38.0 + 9.0 * (n - 1) as f32 + 5.8; let mut best = (f32::MAX, c);
    for i in 0..240 { let d = 34.0 + 0.25 * i as f32; let q = c + dir * d; let v = d + 7.0 * crate::biome::gn(q / 34.0, 71) * pal_core::math::smoothstep(38.0 * 0.6, 46.0, d) + 0.7 * crate::biome::gn(q / 6.0, 72); if (v - want).abs() < best.0 { best = ((v - want).abs(), q) } } best.1
}
/// Every bench is one house: all its stones wear the same number, and they lie together the way a crew leaves them. A pair with slabs beside it, a sledge that lost its load, a dry wall against the wind with the bench behind it.
/// On the third bench one stone wears somebody else's number. One step or one jump leads around each group; the Balance touches all four benches.
fn benches(p: &mut Plan) {
    for (n, no) in [(1, 7), (2, 6), (3, 5), (4, 2)] { let r = 34.8 + 9.0 * n as f32; let step = 34.0 / r; for side in [-1.0f32, 1.0] { for i in 0..((1.85 / step) as i32 + 1) { let a = side * (0.34 + 0.10 * (n % 2) as f32 + step * i as f32); if a.abs() > 2.15 { continue }
        let kind = (n + i + (side > 0.0) as i32) % 3; let mut lay = |m: String, off: f32, turn: f32| { let b = a + side * off / r; let q = bench_at(n, b); put(p, &m, q, if m.ends_with("wall_dry") { Y::Span } else { Y::Ground }, turn - b, WHITE); p.clear.push((q, 3.2)); q };
        match kind {
            0 => { let odd = n == 3 && side > 0.0; lay(format!("quill/stone_{no}"), 0.0, 0.06); let q = lay(format!("quill/stone_{}", if odd { 8 } else { no }), 2.9, -0.09); lay("quill/slab_rack".into(), 6.6, 0.12); if odd { let out = (q - vec2(235.0, -380.0)).normalize_or(vec2(1.0, 0.0)); p.loot.push(LootAt { p: q + out * 2.0, kind: LootKind::Chest, yaw: PI - a, y: None }) } }
            1 => { lay("quill/stone_sledge".into(), 0.0, PI * 0.5); lay("quill/stone_spill".into(), 6.2, 0.5); }
            _ => { lay("quill/wall_dry".into(), 0.0, 0.0); lay("quill/wall_dry".into(), 2.5, 0.0); lay(format!("quill/stone_{no}"), 5.4, 0.2); }
        } } } }
}
/// Moves a point away from every road until something of radius `r` stands clear of it.
fn off_road(p: &Plan, q: Vec2, r: f32) -> Vec2 { let mut q = q; for _ in 0..4 { for (a, b, half) in p_roads(p) { let d = b - a; let on = a + d * ((q - a).dot(d) / d.length_squared().max(1e-6)).clamp(0.0, 1.0); let need = half + r + 0.8; let v = q - on; if v.length() < need { q = on + v.normalize_or(vec2(0.0, 1.0)) * need } } } q }
/// A walled garden, 10 by 10 m: the drowned houses had one each, so they were moved as well, wall and soil. One panel is missing toward `gate` (0 north, 1 east, 2 south, 3 west).
fn garden(p: &mut Plan, c: Vec2, gate: usize, grown: bool) {
    let c = off_road(p, c, 7.4); for (side, (o, yaw)) in [(vec2(0., -5.), 0.0f32), (vec2(5., 0.), W), (vec2(0., 5.), 0.0), (vec2(-5., 0.), W)].into_iter().enumerate() { let u = if side % 2 == 0 { vec2(1., 0.) } else { vec2(0., 1.) };
        for i in 0..4 { if side == gate && i == 1 + (side % 2) { continue } put(p, "quill/wall_dry", c + o + u * (2.5 * i as f32 - 3.75), Y::Span, yaw, WHITE) } }
    p.clear.push((c, 8.6));
    if grown { for (x0, x1, kind, height) in [(-3.7, -0.4, Crop::Sunflower, 1.7), (0.4, 3.7, Crop::Lavender, 0.6)] { let (lo, hi) = (c + vec2(x0, -3.6), c + vec2(x1, 3.6)); p.crops.push(CropField { poly: vec![lo, vec2(hi.x, lo.y), hi, vec2(lo.x, hi.y)], kind, height, rows: 0.0, gaps: vec![] }) } } // no paving under a bed: nothing grows on it
    else { for x in [-2.9f32, 0.0, 2.9] { p.paves.push(Pave { lo: c + vec2(x - 0.9, -3.6), hi: c + vec2(x + 0.9, 3.6), cover: Cover::Dirt }) } }
    put(p, if grown { "clutter/scarecrow" } else { "clutter/wheelbarrow_loaded" }, c + vec2(0.0, -0.6), Y::Ground, 0.6 * gate as f32, WHITE);
}
/// Cover in the wide open stretches, always something that got this far and no further.
fn on_the_way(p: &mut Plan) {
    let thing = |p: &mut Plan, m: &str, x: f32, z: f32, a: f32, tint: u32| { let q = off_road(p, vec2(x, z), 2.4); put(p, m, q, Y::Ground, a, if tint == C { WHITE } else { mesh::rgb(tint) }); p.clear.push((q, 4.0)) };
    // the haul from the pit to the town: stones that fell off, two gardens on the way up
    for (m, x, z, a) in [("stone_spill", 238., -548., 0.4), ("stone_sledge", 262., -541., 1.2), ("stone_5", 256., -566., 0.3), ("slab_rack", 284., -548., 0.5), ("stone_spill", 309., -556., 2.0), ("stone_7", 306., -596., 0.8), ("stone_sledge", 330., -601., 1.3), ("stone_2", 336., -556., 0.1), ("stone_spill", 357., -604., 1.0), ("stone_1", 232., -570., 0.9)] { thing(p, &format!("quill/{m}"), x, z, a, C) }
    // the landing on the bay: boats keel up, stones still in the order they came ashore
    for (m, x, z, a, tint) in [("boat_up", 142., -722., 0.5, 0x2F86A6), ("boat_up", 150., -717., 0.7, 0xD9604A), ("stone_4", 166., -712., 0.4, C), ("boat_up", 184., -708., 1.2, 0xE0A83A), ("stone_spill", 204., -700., 0.3, C), ("boat_up", 220., -700., 2.6, 0x3C8F84), ("stone_6", 236., -688., 0.2, C), ("stone_sledge", 214., -682., 2.2, C), ("boat_up", 232., -752., 0.2, 0xF6F2E6), ("stone_1", 190., -686., 0.6, C)] { thing(p, &format!("quill/{m}"), x, z, a, tint) }
    // west of the pit: what was cut and never fetched
    for (m, x, z, a) in [("stone_spill", 172., -414., 0.4), ("slab_rack", 166., -394., 1.2), ("stone_2", 176., -372., 0.2), ("stone_sledge", 158., -424., 0.9), ("stone_7", 160., -358., 0.5), ("slab_rack", 108., -408., 0.3), ("stone_spill", 92., -392., 1.8), ("stone_sledge", 72., -404., 1.6), ("stone_4", 58., -384., 0.4), ("stone_5", 82., -376., 0.7)] { thing(p, &format!("quill/{m}"), x, z, a, C) }
    // the moor between the pit and Lanternmouth's hill: turf cut in strips, stacked beside them two and two
    for j in 0..3 { for i in 0..3 { let (x, z) = (474. + 23.0 * i as f32 + if j % 2 == 0 { 0.0 } else { 11.0 }, -416. + 24.0 * j as f32); if i == 1 && j == 1 { continue } let a = 0.35 + 0.25 * ((i * 3 + j) % 4) as f32; thing(p, "quill/peat_stack", x, z, a, C); thing(p, "quill/peat_stack", x + 3.4, z + 2.6, a + 0.1, C); p.looks.push(Look { lo: vec2(x - 6.5, z - 5.4), hi: vec2(x + 1.0, z - 3.2), fade: 0.5, tint: [0.42, 0.33, 0.28], grass: 0.0 }) } }
    // what the crews set down where the ground was open for more than fifty metres
    for (m, x, z, a) in [("stone_sledge", 253., -499., 0.7), ("stone_spill", 222., -538., 1.4), ("slab_rack", 263., -518., 0.3), ("slab_rack", 351., -641., 1.2), ("stone_spill", 361., -613., 0.6), ("stone_sledge", 346., -624., 0.2), ("stone_spill", 353., -408., 0.3), ("slab_rack", 340., -415., 1.0), ("stone_6", 367., -400., 0.5), ("stone_spill", 338., -716., 0.9), ("stone_4", 340., -735., 0.2), ("stone_sledge", 128., -234., 0.3), ("stone_spill", 134., -213., 1.1)] { thing(p, &format!("quill/{m}"), x, z, a, C) }
    // between the plots a wall reaches back from the houses: that was measured before the houses came
    for z in [-617.6f32, -637.6, -657.6] { for k in 0..3 { put(p, "quill/wall_dry", vec2(434.25 + 2.5 * k as f32, z), Y::Span, 0.0, WHITE) } p.clear.push((vec2(436.7, z), 4.6)) }
    for (x, z, gate, grown) in [(290., -582., 2, true), (340., -580., 3, false), (496., -574., 0, true), (475., -642., 3, true), (456., -622., 0, false), (120., -388., 3, true)] { garden(p, vec2(x, z), gate, grown) }
    for (x, z, k) in [(290., -582., LootKind::Chest), (340., -580., LootKind::Floor), (496., -574., LootKind::Chest), (152., -719., LootKind::AmmoBox), (190., -688.6, LootKind::Floor), (92., -388.6, LootKind::Floor)] { let q = off_road(p, vec2(x, z), if k == LootKind::Chest || x == 340. { 7.4 } else { 2.0 }); p.loot.push(LootAt { p: q - vec2(0., if x == 290. || x == 340. || x == 496. { 2.4 } else { 0. }), kind: k, yaw: 0., y: None }) }
}
/// Whatever wears the wrong house number leads to a find. One thing out of every house, and the letter box of number 8; from none of them the next one can be seen.
/// (mesh, x, z, yaw, tint, number, the plate: right, up, forward and its turn, the find and where it lies)
type Lost = (&'static str, f32, f32, f32, u32, i32, [f32; 4], LootKind, f32, f32);
const LOST: [Lost; 8] = [
    ("clutter/bed", 429.2, -619.0, W, 0x6E9A4A, 5, [0.0, 0.36, 1.12, 0.0], LootKind::AmmoBox, 431.5, -619.0), // beside the washing line, between the walls of 1 and 3: it waits until its sheets are dry
    ("quill/wardrobe", 422.9, -672.0, W, C, 3, [-0.7, 1.3, 0.0, W], LootKind::AmmoBox, 424.1, -673.6), // it fitted no door, so it stands before the neighbour's
    ("quill/grand_piano", 399.5, -592.5, S - 0.35, C, 6, [0.0, 1.0, 0.78, 0.0], LootKind::Chest, 397.0, -590.2),
    ("clutter/bathtub", 352.2, -691.2, -2.47, C, 2, [0.0, 0.36, 0.46, 0.0], LootKind::Floor, 353.8, -693.2),
    ("clutter/fridge", 373.2, -629.0, S - 0.6, C, 1, [0.0, 1.25, 0.41, 0.0], LootKind::Floor, 373.6, -626.2), // on the deck: number 1 wants its lunch with a view
    ("quill/cart_broken", 232.7, -506.9, 4.86, GLAZE_8, 4, [-0.9, 0.5, -0.75, W], LootKind::Chest, 233.4, -510.5),
    ("clutter/crate_wood", 176.4, -474.2, 0.6, C, 7, [0.0, 0.5, 0.52, 0.0], LootKind::Floor, 178.3, -473.0),
    ("clutter/mailbox", 237.4, -411.4, S, 0x35588F, 8, [0.0, 0.55, 0.25, 0.0], LootKind::Chest, 236.3, -412.6)]; // rides the lower wagon of the Balance
/// Number 9 was ordered, delivered to four addresses on the moor and never put together: its front door, its stairs, its bathroom and its fireplace.
pub const NUMBER_9_ON: bool = true;
/// Door glaze of number 9, on everything that belongs to it.
const GLAZE_9: u32 = 0xB23A5E;
/// (piece, x, z, ground, yaw, things round it: mesh, right, back, height over the ground, turn, tint)
type Piece9 = (&'static str, f32, f32, f32, f32, &'static [(&'static str, f32, f32, f32, f32, u32)]);
const NUMBER_9: [Piece9; 4] = [
    ("quill/door_9", 148., -276., 21.9, -0.65, &[("clutter/planter", -2.4, -1.3, 0.0, 0.0, GLAZE_9), ("clutter/planter", 2.4, -1.3, 0.0, 0.0, GLAZE_9), ("quill/letter_heap", 1.1, -1.7, 0.0, 0.5, C), ("clutter/floor_lamp", 1.4, 1.5, 0.09, 0.0, C), ("clutter/chair", -1.2, 1.5, 0.09, 2.6, GLAZE_9), ("quill/wall_dry", -4.85, -4.2, 0.0, 0.0, C), ("quill/wall_dry", -6.0, -2.75, 0.0, W, C), ("quill/wall_dry", 4.85, -4.2, 0.0, 0.0, C), ("quill/wall_dry", 6.0, -2.75, 0.0, W, C), ("clutter/crate_stack", 4.0, 3.4, 0.0, 0.4, C)]),
    ("quill/stairs_9", 132., -444., 31.2, 1.57, &[("quill/wardrobe", -3.2, 1.0, 0.0, 0.5, C), ("clutter/armchair", 3.0, 0.6, 0.0, -0.4, GLAZE_9), ("clutter/crate_stack", 2.6, 4.6, 0.0, 0.2, C), ("quill/stone_sledge", -4.4, 5.6, 0.0, 0.7, C)]),
    ("quill/bath_9", 534., -420., 42.3, 0.9, &[("clutter/bathtub", -1.25, 0.1, 0.12, 1.57, C), ("clutter/sink", 1.2, 1.1, 0.12, 0.0, C), ("clutter/toilet", 0.1, 1.05, 0.12, 0.0, C), ("clutter/crate_wood", 3.4, 1.6, 0.0, 0.5, C)]),
    ("quill/hearth_9", 492., -516., 36.4, 0.5, &[("clutter/rug", 0.0, -2.6, 0.0, 0.0, GLAZE_9), ("clutter/sofa", 0.0, -4.4, 0.0, 3.14, GLAZE_9), ("clutter/armchair", -2.5, -2.5, 0.0, -1.9, 0xE0A83A), ("clutter/bookshelf", 2.9, 0.1, 0.0, 0.0, C), ("clutter/floor_lamp", 2.3, -3.2, 0.0, 0.0, C), ("clutter/crate_stack", -3.0, 1.2, 0.0, 0.3, C)])];
pub fn number_9(p: &mut Plan, _seed: u64) {
    if !NUMBER_9_ON { return }
    for &(m, x, z, y, a, round) in &NUMBER_9 { let c = vec2(x, z); let (r, back) = (vec2(a.cos(), -a.sin()), vec2(a.sin(), a.cos())); let at = |u: f32, v: f32| c + r * u + back * v;
        p.pads.push(Pad { c, half: vec2(6.0, 6.0), y, blend: 9.0 }); p.clear.push((c, 11.0)); put(p, m, c, Y::Ground, a, mesh::rgb(GLAZE_9));
        for &(n, u, v, up, turn, tint) in round { put(p, n, at(u, v), if n.ends_with("wall_dry") { Y::Span } else { Y::Up(up) }, a + turn, if tint == C { WHITE } else { mesh::rgb(tint) }) }
        let finds: &[(f32, f32, f32, LootKind)] = match m { "quill/door_9" => &[(-0.2, 1.7, 0.1, LootKind::Floor), (-3.0, 2.6, 0.0, LootKind::Chest)], "quill/stairs_9" => &[(0.0, 5.0, 3.5, LootKind::Chest), (2.0, 3.4, 0.0, LootKind::Floor)], "quill/bath_9" => &[(0.4, -0.5, 0.12, LootKind::Floor), (2.9, -0.6, 0.0, LootKind::AmmoBox)], _ => &[(0.0, -1.9, 0.0, LootKind::Floor), (3.2, -1.6, 0.0, LootKind::Chest)] };
        for &(u, v, up, kind) in finds { p.loot.push(LootAt { p: at(u, v), kind, yaw: a, y: Some(y + up) }) } }
    // a worn path leads through the gap in the garden wall to the only door on the moor
    let door = NUMBER_9[0]; let (c, back) = (vec2(door.1, door.2), vec2(door.4.sin(), door.4.cos())); let step = |v: f32| { let q = c + back * v; (q.x, q.y) }; way(p, &[step(-9.0), step(-5.0), step(-1.0)], 0.9);
    // what fell off between the four: along the way from the fireplace to the bathroom, and south of the pit
    for (m, x, z, a, tint) in [("clutter/crate_stack", 508., -486., 0.7, C), ("quill/wardrobe", 494., -470., 2.2, C), ("quill/cart_broken", 524., -478., 1.1, C), ("quill/peat_stack", 512., -452., 0.6, C), ("quill/stone_spill", 288., -334., 0.6, C), ("quill/slab_rack", 268., -324., 1.0, C), ("quill/stone_sledge", 300., -318., 0.3, C), ("quill/stone_4", 246., -326., 0.4, C), ("quill/stone_sledge", 452., -448., 1.4, C), ("quill/stone_spill", 416., -440., 0.2, C)] { let q = off_road(p, vec2(x, z), 2.4); put(p, m, q, if m.ends_with("cart_broken") { Y::Tilt } else { Y::Ground }, a, if tint == C { WHITE } else { mesh::rgb(tint) }); p.clear.push((q, 4.0)) }
}
/// Cover for whoever crosses open ground on foot, each piece where somebody working there would leave it: logs at the edge of the wood, stones picked off the moor beside the road.
/// Two equal pieces stand at least 40 m apart. Ground height is given where the slope is too steep for the piece to stand without a level pad.
pub const COVER_ON: bool = true;
const COVER: [(&str, f32, f32, f32, Option<f32>); 23] = [
    ("log_stack", 213.0, -487.5, 0.35, None), ("stone_heap", 174.0, -496.5, 0.9, None), ("stone_heap", 246.0, -508.0, 2.2, None), // the road over the moor
    ("stone_heap", 206.0, -522.0, 0.2, Some(34.1)), ("log_stack", 228.0, -535.0, -0.4, Some(31.7)),
    ("log_stack", 500.0, -484.0, 0.6, None), ("stone_heap", 306.0, -550.0, 1.3, None), ("stone_heap", 207.0, -283.0, 0.5, None),
    ("log_stack", 470.0, -630.0, 1.45, None), ("log_stack", 446.0, -760.0, 0.2, None), ("log_stack", 124.0, -735.0, 1.1, None), ("stone_heap", 356.0, -828.0, 0.7, None), ("stone_heap", 212.0, -698.0, 1.9, None), ("log_stack", 237.0, -721.0, 0.9, None), // the shores
    ("stone_heap", 325.0, -456.0, 1.6, None), // between moor and town
    // in town, where twelve metres had nothing: a cart that has just arrived, slabs beside the road, timber for the tower, two low garden walls and what was dug out of the garden
    ("quill/removal_cart", 408.5, -583.0, 1.25, None), ("quill/slab_rack", 391.0, -587.0, 0.15, None), ("log_stack", 366.0, -606.0, 0.3, None), ("stone_heap", 469.0, -653.0, 0.4, None),
    ("quill/wall_dry", 455.75, -602.5, 0.0, None), ("quill/wall_dry", 458.25, -602.5, 0.0, None), ("quill/wall_dry", 461.5, -658.5, 0.0, None), ("quill/wall_dry", 464.0, -658.5, 0.0, None)];
fn cover(p: &mut Plan) {
    if !COVER_ON { return }
    for &(m, x, z, a, level) in &COVER { let c = vec2(x, z); let (n, y) = match m { "quill/wall_dry" => (m.to_string(), Y::Span), "quill/removal_cart" => (m.to_string(), Y::Tilt), "quill/slab_rack" => (m.to_string(), Y::Ground), _ => (format!("clutter/{m}"), Y::Ground) };
        put(p, &n, c, y, a, if m.ends_with("cart") { mesh::rgb(GLAZE_9) } else { WHITE }); p.clear.push((c, 4.0));
        if let Some(y) = level { p.pads.push(Pad { c, half: vec2(2.6, 2.6), y, blend: 5.0 }) } }
}
/// The salvage crew sells what the bay gave back: eight lots round a hollow between Carillon and Lanternmouth, each beside a red and white staff that shows its number from afar.
/// A staff, its number and nothing else = lot 7. Whoever did not want to bid dragged the safe down the slope; the marks in the grass lead to it, among the ferns at the edge of the wood.
pub const SALE_ON: bool = true;
/// Lot number, mesh, x, z, height over the ground, yaw, colour, then where its staff stands.
type Lot = (i32, &'static str, f32, f32, Y, f32, u32, f32, f32);
const LOTS: [Lot; 7] = [
    (1, "quill/boat_up", 233.4, -157.6, Y::Tilt, 0.5, 0x3C8F84, 235.8, -156.2), (2, "clutter/crate_stack", 230.2, -166.0, Y::Ground, W + 0.2, C, 231.6, -164.2), (3, "clutter/container_open", 234.6, -175.4, Y::Ground, -2.2, 0xE0A83A, 238.0, -174.6),
    (4, "clutter/car_pickup", 257.0, -177.4, Y::Tilt, 0.9, 0xD9604A, 254.4, -176.6), (5, "clutter/statue_surveyor", 261.6, -167.0, Y::Ground, W, C, 258.8, -165.6), (6, "clutter/sofa", 258.6, -157.4, Y::Ground, W + 0.3, 0x35588F, 256.8, -158.8), (8, "clutter/log_stack", 246.4, -181.4, Y::Ground, 0.15, C, 243.6, -180.4)];
fn sale(p: &mut Plan) {
    if !SALE_ON { return }
    let staff = |p: &mut Plan, n: i32, x: f32, z: f32| { let to = vec2(245.4, -162.0) - vec2(x, z); let a = (-to.x).atan2(-to.y); let f = vec2(-a.sin(), -a.cos());
        put(p, "clutter/survey_staff", vec2(x, z), Y::Ground, a, WHITE);
        for (side, yaw) in [(0.1, a), (-0.1, a + S)] { p.props.push(Prop { mesh: format!("north/no_{n}"), p: vec2(x, z) + f * side, y: Y::Up(2.35), yaw, scale: 0.55, tint: WHITE, r: 0.0 }) } };
    for (n, m, x, z, y, a, tint, sx, sz) in LOTS { put(p, m, vec2(x, z), y, a, mesh::rgb(tint)); p.clear.push((vec2(x, z), 5.0)); staff(p, n, sx, sz) }
    p.pads.push(Pad { c: vec2(261.6, -167.0), half: vec2(2.6, 2.6), y: 30.7, blend: 6.0 }); p.pads.push(Pad { c: vec2(234.6, -175.4), half: vec2(3.6, 3.6), y: 29.1, blend: 6.0 });
    // the rest of lot 2 and of lot 6: more boxes, a sitting room without a room
    for (m, x, z, a, tint) in [("crate_stack", 229.6, -168.9, 0.4, C), ("barrel", 231.5, -167.6, 0.0, C), ("crate_wood", 231.9, -169.4, 0.7, C), ("rug", 257.2, -155.9, 0.3, 0xE0A83A), ("armchair", 255.4, -154.4, -2.6, 0x35588F), ("floor_lamp", 259.9, -155.4, 0.0, C), ("bookshelf", 260.6, -159.4, W + 0.3, C)] { put(p, &format!("clutter/{m}"), vec2(x, z), Y::Ground, a, mesh::rgb(tint)) }
    // the sale itself: a trailer to stand on, benches up the slope, one bidder who stood on his
    put(p, "clutter/farm_trailer", vec2(245.4, -171.0), Y::Tilt, W, WHITE); put(p, "city/sun_umbrella", vec2(248.6, -172.4), Y::Ground, 0.0, mesh::rgb(0xEE6345)); put(p, "clutter/desk", vec2(249.4, -170.4), Y::Ground, S - 0.2, WHITE); put(p, "clutter/chair", vec2(249.4, -171.5), Y::Ground, S, WHITE);
    for (x, z, a) in [(241.6, -163.4, 0.08), (245.3, -163.0, 0.0), (249.2, -163.5, -0.1), (242.0, -160.2, 0.05), (249.0, -160.3, -0.06)] { put(p, "clutter/bench", vec2(x, z), Y::Ground, a, WHITE) }
    // lot 7: bare earth under a staff, drag marks, the safe with the trolley that gave up
    let safe = vec2(258.9, -193.2); staff(p, 7, 251.6, -181.6); p.looks.push(Look { lo: vec2(248.2, -184.6), hi: vec2(250.6, -182.4), fade: 0.4, tint: [0.72, 0.62, 0.5], grass: 0.0 }); p.paves.push(Pave { lo: vec2(248.4, -184.4), hi: vec2(250.4, -182.6), cover: Cover::Dirt });
    way(p, &[(249.4, -183.5), (252.0, -187.4), (255.8, -189.4), (258.2, -192.2)], 0.6);
    for (x, z, a) in [(257.6, -195.0, 0.4), (259.0, -195.9, 2.1), (261.4, -193.2, 3.6), (260.7, -191.6, 5.0), (257.0, -193.4, 1.2), (261.9, -195.4, 0.0)] { put(p, "nature/fern_a", vec2(x, z), Y::Ground, a, WHITE) }
    put(p, "room/safe", safe, Y::Tilt, 0.9, WHITE); put(p, "clutter/hand_trolley", safe + vec2(-1.3, 0.9), Y::Tilt, 2.4, WHITE); p.clear.push((safe, 1.3));
    for (x, z, k) in [(260.0, -194.8, LootKind::Chest), (245.4, -167.9, LootKind::Floor), (256.4, -157.0, LootKind::Floor), (232.9, -160.4, LootKind::AmmoBox)] { p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0.0, y: None }) }
    // cover on the way in: from the north road, from Lanternmouth
    for (m, x, z, a) in [("stone_heap", 285.0, -146.0, 0.4), ("log_stack", 214.0, -181.0, 1.1), ("stone_heap", 246.0, -141.0, 1.9)] { put(p, &format!("clutter/{m}"), vec2(x, z), Y::Ground, a, WHITE); p.clear.push((vec2(x, z), 4.0)) }
}
const DECK: f32 = 35.91;
fn wrong_numbers(p: &mut Plan) {
    for &(m, x, z, a, tint, n, [right, up, fwd, turn], find, fx, fz) in &LOST { let q = vec2(x, z); let f = vec2(-a.sin(), -a.cos()); let r = vec2(-f.y, f.x);
        let high = match n { 1 => Some(DECK), 8 => Some(WAGON), _ => None }; let y = |up: f32| high.map_or(Y::Up(up), |h| Y::Abs(h + up));
        put(p, m, q, if m.ends_with("cart_broken") { Y::Tilt } else { y(0.0) }, a, if tint == C { WHITE } else { mesh::rgb(tint) }); p.clear.push((q, 6.0));
        p.props.push(Prop { mesh: format!("north/no_{n}"), p: q + r * right + f * fwd, y: y(up), yaw: a + turn, scale: if n == 8 { 0.24 } else { 0.32 }, tint: WHITE, r: 0.0 });
        p.loot.push(LootAt { p: vec2(fx, fz), kind: find, yaw: a, y: high }) }
    put(p, "quill/mantel_clock", vec2(176.4, -474.2), Y::Up(1.0), 0.5, WHITE);
}
/// What is in both towns: (house, mesh, u, v, storey, height over the floor) in the dry house. The drowned twin hangs or lays the same thing in a better place.
pub(super) const PAIRS: [(i32, &str, f32, f32, i32, f32); 7] = [(1, "quill/kettle", 6.6, 2.4, 0, 0.77), (2, "quill/mantel_clock", 4.4, 13.6, 0, 1.0), (3, "quill/mantel_clock", 5.0, 3.6, 0, 0.77), (4, "quill/kettle", 1.0, 1.0, 0, 1.0), (5, "quill/kettle", 4.3, 2.9, 1, 0.77), (6, "quill/kettle", 3.4, 7.9, 1, 0.77), (7, "quill/mantel_clock", 3.9, 4.4, 1, 0.77)];
fn pairs(p: &mut Plan) { for (n, m, u, v, s, h) in PAIRS { let (nw, west) = plot(n); put(p, m, vec2(if west { nw.x + u } else { nw.x + 10. - u }, nw.y + v), Y::Abs(STREET + 0.01 + 4. * s as f32 + h), if west { W } else { E }, WHITE) } }

/// What the crew leaves around its tower: ribs in the order they go up, the rope they measure with, a plank bending on its frame, dinner for eight.
fn square(p: &mut Plan) {
    for (m, x, z, a) in [("rib_row", 396.6, -640.2, 0.0), ("rope_line", 396.2, -635.9, 0.0), ("steam_frame", 392.4, -624.2, W + 0.25), ("crew_table", 389.4, -631.2, W - 0.12)] { put(p, &format!("quill/{m}"), vec2(x, z), Y::Ground, a, WHITE) }
    for (x, z, a) in [(386.9, -622.0, 0.3), (387.6, -620.3, 0.45)] { put(p, "clutter/log_pile", vec2(x, z), Y::Ground, a, WHITE) } put(p, "clutter/barrel", vec2(394.6, -621.6), Y::Ground, 0.0, WHITE); put(p, "clutter/crate_wood", vec2(402.6, -642.4), Y::Ground, 0.3, WHITE);
    // worn from door to door: street, table, tower; street, shop; tower, lake
    way(p, &[(411., -636.8), (403., -634.2), (393.5, -633.4), (386.6, -629.)], 0.95); way(p, &[(411., -622.6), (400., -619.4), (391., -618.4), (385., -616.4)], 0.95); way(p, &[(385.2, -633.), (378., -645.), (371.5, -658.), (366.5, -668.)], 0.9);
    p.loot.push(LootAt { p: vec2(396.6, -643.6), kind: LootKind::Floor, yaw: 0.0, y: None });
}
/// A foot path: painted, never graded.
fn way(p: &mut Plan, pts: &[(f32, f32)], half: f32) { p.paths.push(Road { pts: pts.iter().map(|q| vec2(q.0, q.1)).collect(), half, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "quill path".into() }) }

/// Five small things one can enter: the shop, the post office, the boat shed, three bathing huts (Moving Day has its own function).
fn small_places(p: &mut Plan, seed: u64) {
    // the shop looks across the square at the tower; the post office is the first house on the road from the east
    { let mut s = Site::new(p, "Quillhaven", 415., -650., STREET, 74., false, seed ^ 0x51); s.p.pois.pop(); // same place, no second name on the map
        s.pad(-30., 40., 6.5, 6.5, 5.); s.pad(30., 45., 7., 7., 8.);
        let i = s.bld(-30., 40., 0, Bld::new("brick", Use::Shop, 2, 2, 1, Roof::Gable).accent(0xE0A83A).loot(1.0)); s.p.blds[i].seed = 0x5180;
        let i = s.bld(30., 45., 2, Bld::new("brick", Use::Office, 2, 2, 1, Roof::Gable).finish(1).bare()); s.p.blds[i].seed = 0x5181; }
    for (x, z, a) in [(382.2, -617.2, N), (388.4, -617.4, N)] { put(p, "clutter/planter", vec2(x, z), Y::Ground, a, mesh::rgb(0xE0A83A)) }
    // post office, rect 440..450, -610..-600, front to the road in the south
    put(p, "quill/post_sign", vec2(438.2, -597.4), Y::Ground, S, WHITE); let f = Y::Abs(STREET + 0.01);
    for (m, x, z, a) in [("quill/letter_rack", 444.4, -609.35, S), ("quill/letter_heap", 446.6, -608.1, 0.4), ("clutter/counter", 443.4, -606.0, S), ("clutter/counter", 445.1, -606.0, S), ("clutter/chair", 443.6, -607.4, S), ("clutter/desk", 440.9, -607.6, E), ("clutter/crate_stack", 448.8, -608.8, W), ("clutter/crate_wood", 449.0, -606.6, 0.2), ("clutter/bench", 449.2, -603.2, W)] { put(p, m, vec2(x, z), f, a, WHITE) }
    put(p, "clutter/hand_cart", vec2(450.9, -598.2), Y::Ground, 0.5, mesh::rgb(GLAZE_8)); way(p, &[(445., -599.), (444., -594.), (443., -588.6)], 1.0); way(p, &[(443., -595.), (432., -595.5), (419., -598.)], 0.9);
    for (x, z, k) in [(447.8, -601.6, LootKind::Floor), (442.0, -609.0, LootKind::Chest), (441.4, -601.8, LootKind::AmmoBox)] { p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: S, y: Some(STREET) }) }
    // the boat shed: land door to the town, open to the lake
    let c = vec2(363., -668.); put(p, "quill/boat_shed", c, Y::Abs(20.05), E, WHITE); for i in 0..5 { p.clear.push((c + vec2(4. - 3.4 * i as f32, 0.), 6.5)) }
    put(p, "clutter/boat_small", vec2(357.6, -668.), Y::Abs(18.25), E, mesh::rgb(GLAZE_8)); put(p, "clutter/crate_wood", vec2(364.0, -666.0), Y::Abs(20.06), 0.3, WHITE);
    p.loot.push(LootAt { p: vec2(367.4, -665.4), kind: LootKind::Floor, yaw: W, y: None }); p.loot.push(LootAt { p: vec2(364.0, -670.2), kind: LootKind::Chest, yaw: W, y: Some(20.05) });
    // three bathing huts look at the water; one horse did not stop in time
    for (x, z, a, tint) in [(356.2, -680.4, 2.1, 0xD9604A), (360.8, -685.6, 2.0, 0x3C8F84), (365.4, -689.2, 1.85, 0xE0A83A)] { let q = vec2(x, z); put(p, "quill/bathing_hut", q, Y::Ground, a, mesh::rgb(tint)); p.clear.push((q, 4.5)) }
    p.loot.push(LootAt { p: vec2(362.6, -682.6), kind: LootKind::Floor, yaw: W, y: None }); way(p, &[(366.5, -668.), (367.5, -676.), (364.5, -683.), (362.4, -686.4)], 0.8);
}

/// Number 4 is being painted inside. Its furniture stands behind the house exactly as in its rooms, upstairs next to downstairs, so one walks through a house without walls.
const LAWN: &[Piece] = &[("sofa", 3.4, 1.0, 0, L::So, 0xD9604A), ("rug", 3.4, 2.6, 0, L::So, 0xE0A83A), ("armchair", 1.2, 3.4, 0, L::Bk, 0x3C8F84), ("floor_lamp", 0.7, 1.0, 0, L::Bk, C), ("bookshelf", 6.6, 0.5, 0, L::So, C), ("counter", 9.4, 4.0, 0, L::St, 0xE0A83A), ("sink", 9.4, 2.4, 0, L::St, C), ("fridge", 9.3, 8.9, 0, L::St, C), ("table", 5.4, 7.6, 0, L::So, C), ("chair", 5.4, 6.6, 0, L::So, 0xD9604A), ("chair", 5.4, 8.6, 0, L::No, 0xD9604A), ("cabinet", 0.7, 10.6, 0, L::Bk, C), ("tv_stand", 3.6, 14.2, 0, L::No, C),
    ("bed", 1.5, 2.2, 1, L::Bk, 0x35588F), ("rug", 3.8, 2.4, 1, L::Bk, 0xD9604A), ("cabinet", 0.6, 6.4, 1, L::Bk, C), ("desk", 9.3, 3.2, 1, L::St, C), ("chair", 8.3, 3.2, 1, L::Bk, 0xE0A83A), ("bathtub", 8.6, 8.6, 1, L::St, C), ("toilet", 9.4, 6.6, 1, L::St, C), ("bed", 1.5, 12.4, 1, L::Bk, 0xE0A83A), ("bookshelf", 5.2, 14.4, 1, L::No, C)];
fn moving_day(p: &mut Plan) {
    p.claim("quill", vec2(438., -658.), vec2(466., -636.), false); p.pads.push(Pad { c: vec2(451.5, -647.5), half: vec2(13., 9.), y: STREET - 0.1, blend: 9. });
    let nw = |s: i32| vec2(if s == 0 { 440.5 } else { 453.0 }, -655.0);
    for s in 0..2 { put(p, if s == 0 { "quill/string_plan" } else { "quill/string_plan_up" }, nw(s) + vec2(5., 7.5), Y::Ground, 0., WHITE); let a = nw(s); p.paves.push(Pave { lo: a, hi: a + vec2(10., 15.), cover: Cover::Gravel }); p.looks.push(Look { lo: a, hi: a + vec2(10., 15.), fade: 0.4, tint: [1.0, 1.0, 0.96], grass: 0.25 }) }
    for &(m, u, v, s, l, tint) in LAWN { put(p, &format!("clutter/{m}"), nw(s) + vec2(u, v), Y::Ground, match l { L::St => W, L::Bk => E, L::No => N, L::So => S }, mesh::rgb(tint)) }
    // the windows came along: a curtain wherever the house has one
    for (s, u, v, a, tint) in [(0, 0., 2.5, W, 0xD9604A), (0, 0., 12.5, W, 0xD9604A), (0, 10., 12.5, E, 0xE0A83A), (0, 7.5, 0., N, 0xE0A83A), (1, 0., 7.5, W, 0x35588F), (1, 10., 2.5, E, 0x35588F), (1, 10., 12.5, E, 0x3C8F84), (1, 2.5, 15., S, 0x3C8F84)] { put(p, "quill/curtain", nw(s) + vec2(u, v), Y::Ground, a, mesh::rgb(tint)) }
    put(p, "quill/lawn_sign", vec2(451.75, -641.4), Y::Ground, S, WHITE);
    way(p, &[(419., -637.5), (430., -637.4), (437.6, -640.), (440.8, -647.5)], 0.95); way(p, &[(450.2, -643.), (453.4, -643.)], 0.8);
    for (x, z, k) in [(446.6, -652.0, LootKind::Floor), (448.6, -642.4, LootKind::Chest), (456.8, -646.4, LootKind::Floor), (461.6, -642.0, LootKind::AmmoBox)] { p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: W, y: None }) }
}
/// One thing before each door that says who lives behind it (number 4 has its white bench, barrel and cart).
fn doorsteps(p: &mut Plan) {
    // 1 watches the tower; 2 has not unpacked; 3 got its table the wrong way up; 5 put a chair out to look at the wardrobe nobody ordered; 6 and 7 cook against each other
    for (m, x, z, a) in [("quill/spyglass", 422.6, -604.0, 1.12), ("clutter/crate_stack", 407.7, -604.4, E), ("clutter/crate_wood", 407.4, -611.4, 0.3), ("quill/table_up", 422.7, -630.2, 0.2), ("clutter/chair", 423.0, -663.4, W + 0.3), ("quill/menu_6", 410.6, -669.4, E + 0.1), ("quill/menu_7", 410.6, -685.4, E - 0.1)] { put(p, m, vec2(x, z), Y::Ground, a, WHITE) }
}

/// Harvest, surface and solidity of this region's own meshes (`quill/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    use Resource::*; let i = |h: Option<(Resource, f32, u16)>, surface| Some(Info { harvest: h.map(|(res, hp, yield_)| Harvest { res, hp, yield_ }), surface, solid: true });
    match name { "promise_tower" => i(None, Surface::Wood), "door_8" | "door_9" | "bath_9" | "hearth_9" => i(None, Surface::Brick), "stairs_9" => i(None, Surface::Wood), "roof_8" => Some(Info { harvest: None, surface: Surface::Concrete, solid: false }), "surround" => i(Some((Brick, 150.0, 18)), Surface::Brick), "brick_cube" => i(Some((Brick, 220.0, 40)), Surface::Brick), "removal_cart" | "cart_broken" => i(Some((Wood, 200.0, 34)), Surface::Wood),
        n if n.starts_with("roof_") => Some(Info { harvest: None, surface: Surface::Concrete, solid: false }), n if n.starts_with("bond_") => i(Some((Brick, 180.0, 24)), Surface::Brick), n if n.starts_with("stone_") => i(Some((Brick, 260.0, 60)), Surface::Concrete), "slab_rack" => i(Some((Brick, 220.0, 40)), Surface::Concrete), "wall_dry" => i(Some((Brick, 220.0, 24)), Surface::Brick), "wire_saw" => i(None, Surface::Metal), "rail_run" | "string_plan_up" => Some(Info { harvest: None, surface: Surface::Metal, solid: false }), "peat_stack" => i(Some((Wood, 220.0, 34)), Surface::Dirt), "boat_up" => i(Some((Wood, 220.0, 44)), Surface::Wood), "kitchen_bridge" | "boat_shed" => i(None, Surface::Wood), "bathing_hut" => i(Some((Wood, 260.0, 50)), Surface::Wood), "rib_row" => i(Some((Wood, 240.0, 60)), Surface::Wood), "steam_frame" | "crew_table" | "letter_rack" => i(Some((Wood, 160.0, 34)), Surface::Wood), "rope_line" | "string_plan" | "letter_heap" => Some(Info { harvest: None, surface: Surface::Wood, solid: false }), "hewing_bench" => i(Some((Wood, 180.0, 40)), Surface::Wood), "birch_stump" => i(Some((Wood, 90.0, 20)), Surface::Wood),
        "balance_track" | "balance_wagon" => i(None, Surface::Wood), "cut_block" => i(Some((Brick, 260.0, 60)), Surface::Concrete), "teaspoon" => Some(Info { harvest: None, surface: Surface::Metal, solid: false }), "kettle" => i(Some((Metal, 30.0, 6)), Surface::Metal), "mantel_clock" => i(Some((Wood, 40.0, 6)), Surface::Wood), "wardrobe" => i(Some((Wood, 120.0, 22)), Surface::Wood), "grand_piano" => i(Some((Wood, 220.0, 44)), Surface::Wood), _ => None }
}
