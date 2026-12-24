//! Region `north`: Emberside, the reservoir with drowned Underquill, Sluicegate, the abbey, the cape. Area (x; z): -230..115; -950..-200. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//!
//! THE TWIN RULE, a contract with region `quill`: Quillhaven is Underquill mirrored, brick for brick: x' = 300 - x, z' = z - 240, a yaw becomes -yaw. All corners on multiples of 5 m.
//! | Plot | Underquill x0..x1; z0..z1 | street side | Quillhaven x0..x1; z0..z1 | street side |
//! |---|---|---|---|---|
//! | 1 | -135..-125; -375..-360 | E | 425..435; -615..-600 | W |
//! | 2 | -105..-95; -375..-360  | W | 395..405; -615..-600 | E |
//! | 3 | -135..-125; -395..-380 | E | 425..435; -635..-620 | W |
//! | 4 | -135..-125; -415..-400 | E | 425..435; -655..-640 | W |
//! | 5 | -135..-125; -435..-420 | E | 425..435; -675..-660 | W |
//! | 6 | -105..-95; -435..-420  | W | 395..405; -675..-660 | E |
//! | 7 | -105..-95; -455..-440  | W | 395..405; -695..-680 | E |
//! | 8 | -135..-125; -455..-440 | E: bare floor, the house was moved in one piece | 425..435; -695..-680 | W: doorstep only, it went to the wrong address |
//! | 0 | the Stay-Lit, centre (-75, -387.5) | | centre (375, -627.5) | |
//! Street 20 m wide, centre x = -115 / 415; the square lies between plots 2 and 6, open towards the tower. Style brick, 2 x 3 cells, storeys of 4 m: two, but three for houses 1 and 6 (`Plot::third` not empty); ridge along z. Floors: Underquill 16, Quillhaven 20.
//! Same in both twins: `PLOTS` (position, wall tint), `DOWN` (panels of the ground floor), `HEARTH` (loot in front of the hearth on the back wall, local metres from the plot's north-west corner, mirrored for plots with the street west), the stair in the back row at the south end, `north/no_1`..`no_8` on the south gable.
//! `Plot::up`, `truss`, `south`, `north` say what the movers left behind: Underquill only.
//! Stay-Lit profile, outer radius at height above its floor (12 m): 0 7.5 | 4 7.9 | 8 8.0 | 11.5 7.8 | 14.5 7.25 | 17.6 6.3 | 20.5 5.1 | 23.5 3.95 | 26.5 3.2 | 30 2.8 | 33 2.65 | 38 2.66 | 39.7 3.2 | 40 lip.
use super::*;
use crate::out::Info;

/// Reservoir surface (`Lake::level` in pois.rs) and the floors that follow from it: the upper storeys are 0.6 m awash.
const WATER: f32 = 20.6;
const STREET: f32 = 16.0;
const DECK: f32 = 21.2;
/// Ground floor panels of every house (street side, back, south end, north end) and the hearth, shared with `quill`.
pub(super) const DOWN: [&str; 4] = ["wdw", "WWw", "dW", "Ww"];
pub(super) const HEARTH: Vec2 = Vec2::new(1.9, 7.5);
/// n: number; x, z: north-west corner; east: the street lies east; finish, tint: kit paint of the brick (0 rose, 1 limewashed); up: panels of the upper storey (street side, back, south end, north end); third: the same for a third storey, all empty = the house has two; truss: roof trusses left standing (metres from the north end); south, north: gable, `b` whole, `s` only the street half, `.` taken down.
/// Panel letters: W wall, w window (the last sashes), d doorway, o wide opening, h half wall, . nothing. Read from north to south, ends from west to east.
pub(super) struct Plot { pub n: i32, pub x: f32, pub z: f32, pub east: bool, pub finish: u8, pub tint: u32, pub up: [&'static str; 4], pub third: [&'static str; 4], pub truss: &'static [f32], pub south: char, pub north: char }
pub(super) const PLOTS: [Plot; 8] = [
    Plot { n: 1, x: -135., z: -375., east: true, finish: 0, tint: 0xFFFFFF, up: ["dhd", "W.W", "hW", "Wd"], third: ["W..", "Wd.", "..", "dW"], truss: &[2.5, 12.5], south: '.', north: 'b' },
    Plot { n: 2, x: -105., z: -375., east: false, finish: 0, tint: 0xFFE8D4, up: ["d.d", "WdW", "dW", "hW"], third: ["", "", "", ""], truss: &[2.5, 7.5], south: 'b', north: 's' },
    Plot { n: 3, x: -135., z: -395., east: true, finish: 0, tint: 0xEBD0BC, up: ["d.h", "W.W", "Wd", "Wd"], third: ["", "", "", ""], truss: &[2.5], south: 's', north: '.' },
    Plot { n: 4, x: -135., z: -415., east: true, finish: 1, tint: 0xF8F0E2, up: ["dWd", "WdW", "Wd", "Wd"], third: ["", "", "", ""], truss: &[5., 10.], south: 'b', north: 'b' },
    Plot { n: 5, x: -135., z: -435., east: true, finish: 0, tint: 0xF3D8C0, up: ["hd.", "WW.", "..", "dW"], third: ["", "", "", ""], truss: &[], south: '.', north: 'b' },
    Plot { n: 6, x: -105., z: -435., east: false, finish: 0, tint: 0xFFFFFF, up: ["ddW", "WdW", "dW", "Wd"], third: ["dW.", "WW.", "..", "Wd"], truss: &[2.5], south: '.', north: 's' },
    Plot { n: 7, x: -105., z: -455., east: false, finish: 0, tint: 0xEFDCCB, up: ["dWd", "WWW", "dW", "WW"], third: ["", "", "", ""], truss: &[7.5], south: 'b', north: 'b' },
    Plot { n: 8, x: -135., z: -455., east: true, finish: 1, tint: 0xFFFFFF, up: ["", "", "", ""], third: ["", "", "", ""], truss: &[], south: '.', north: '.' },
];
fn at(p: &mut Plan, mesh: &str, x: f32, z: f32, y: f32, yaw: f32, tint: [u8; 3]) { p.props.push(Prop { mesh: mesh.into(), p: vec2(x, z), y: Y::Abs(y), yaw, scale: 1.0, tint, r: 0.0 }) }
fn loot(p: &mut Plan, kind: LootKind, x: f32, z: f32, y: f32, yaw: f32) { p.loot.push(LootAt { p: vec2(x, z), kind, yaw, y: Some(y) }) }

/// A house the movers emptied: walls, floors and stair stay, doors, glass and roof went uphill.
fn shell(p: &mut Plan, q: &Plot) {
    if q.n == 8 { for i in 0..2 { for j in 0..3 { at(p, "kit/brick/foundation", q.x + 2.5 + 5. * i as f32, q.z + 2.5 + 5. * j as f32, STREET, 0., WHITE); at(p, "kit/brick/floor", q.x + 2.5 + 5. * i as f32, q.z + 2.5 + 5. * j as f32, STREET, 0., WHITE) } } return }
    let t = mesh::rgb(q.tint); let (x0, z0, x1, z1) = (q.x, q.z, q.x + 10., q.z + 15.); let kit = |s: &str| format!("kit/brick/{s}"); let fin = ["", "b", "c", "d"][q.finish as usize & 3]; let painted = |s: &str| if fin.is_empty() { format!("kit/brick/{s}") } else { format!("kit/brick/{s}.{fin}") }; let three = !q.third[3].is_empty(); let top = STREET + if three { 12. } else { 8. };
    let part = |c: char| match c { 'W' => "wall", 'w' => "wall_window", 'd' => "wall_door", 'o' => "wall_wide", 'h' => "wall_half", _ => "" };
    let (street, back) = if q.east { ((x1, E), (x0, W)) } else { ((x0, W), (x1, E)) };
    for (s, pat) in [(0, &DOWN), (1, &q.up), (2, &q.third)] { if s == 2 && !three { break } let y = STREET + 4. * s as f32; let wall = |c: char, i: usize| if s == 0 && matches!(c, 'w' | 'd') { format!("kit/kilnhouse/{}{}", if c == 'w' { "shell_window" } else { "shell_door" }, match (q.finish, (q.n as usize + s + i) % 2) { (1, 0) => ".b", (1, _) => ".c", _ => "" }) } else { let n = part(c); if n.is_empty() { String::new() } else { painted(n) } }; // the drowned floor has the same openings without glass or door leaves: glass is drawn after the water and would float on it
        for (k, (x, yaw)) in [street, back].into_iter().enumerate() { for (i, c) in pat[k].chars().enumerate() { let n = wall(c, i + k); if !n.is_empty() { at(p, &n, x, z0 + 2.5 + 5. * i as f32, y, yaw, t) } } }
        for (k, (z, yaw)) in [(z1, S), (z0, N)].into_iter().enumerate() { for (i, c) in pat[k + 2].chars().enumerate() { let n = wall(c, i + k + 1); if !n.is_empty() { at(p, &n, x0 + 2.5 + 5. * i as f32, z, y, yaw, t) } } }
        for (x, z) in [(x0, z0), (x1, z0), (x0, z1), (x1, z1)] { if s == 2 && z == z1 { continue } at(p, &kit("corner"), x, z, y, 0., t) } }
    // floors and the stair: back row, climbing north from the south end
    let sx = if q.east { x0 + 2.5 } else { x1 - 2.5 }; for i in 0..2 { for j in 0..3 { let (x, z) = (x0 + 2.5 + 5. * i as f32, z0 + 2.5 + 5. * j as f32); at(p, &kit("foundation"), x, z, STREET, 0., WHITE); at(p, &kit("floor"), x, z, STREET, 0., WHITE); at(p, &kit(if x == sx && j == 2 { "floor_stairwell" } else { "floor" }), x, z, STREET + 4., 0., WHITE) } } at(p, &kit("stairs"), sx, z1 - 2.5, STREET, 0., WHITE);
    // a third storey: dry floor over the two northern bays, its stair in the back row climbing south
    if three { for i in 0..2 { for j in 0..2 { let (x, z) = (x0 + 2.5 + 5. * i as f32, z0 + 2.5 + 5. * j as f32); let well = x == sx && j == 0; at(p, &kit(if well { "floor_stairwell" } else { "floor" }), x, z, STREET + 8., if well { S } else { 0. }, WHITE) } } at(p, &kit("stairs"), sx, z0 + 2.5, STREET + 4., S, WHITE) }
    for (g, z, yaw) in [(q.north, z0, N), (q.south, z1, S)] { for (x, l) in [(x0 + 2.5, yaw == N), (x1 - 2.5, yaw != N)] { if g == 'b' || g == 's' && (x > x0 + 5.) == q.east { at(p, &painted(if l { "gable_l" } else { "gable_r" }), x, z, top, yaw, t) } } }
    let hx = if q.east { x0 + 0.65 } else { x1 - 0.65 }; at(p, "north/hearth_stack", hx, z0 + HEARTH.y, STREET + 4., if q.east { E } else { W }, WHITE);
    for d in q.truss { at(p, "north/truss", x0 + 5., z0 + d, if three && *d > 10. { STREET + 8. } else { top }, 0., WHITE) }
    // the number hangs on the south end above the water, on the gable or on a closed panel; without a wall there (house 5) on the north end
    let no = format!("north/no_{}", q.n); if q.south != '.' { at(p, &no, if q.east { x1 - 2.5 } else { x0 + 2.5 }, z1 + 0.14, top + 0.9, S, WHITE) } else if let Some(i) = q.up[2].find('W') { at(p, &no, x0 + 2.5 + 5. * i as f32, z1 + 0.14, STREET + 6.4, S, WHITE) } else if let Some(i) = q.up[3].find('W') { at(p, &no, x0 + 2.5 + 5. * i as f32, z0 - 0.14, STREET + 6.4, N, WHITE) }
}
/// Underquill, the brickmakers' village under the reservoir. Story: every brick numbered, the whole street carried uphill in one summer; only the tower stayed, because its fire was lit.
fn underquill(p: &mut Plan) {
    p.pads.push(Pad { c: vec2(-114., -407.5), half: vec2(26., 51.), y: STREET - 0.1, blend: 10. }); p.pads.push(Pad { c: vec2(-75., -387.5), half: vec2(10., 10.), y: 11.9, blend: 6. });
    for q in &PLOTS { shell(p, q) }
    at(p, "north/stay_lit", -75., -387.5, 12., 0., WHITE); at(p, "north/stay_lit_rooms", -75., -387.5, 12., 0., WHITE);
    // the keeper's way: east shore, tower, square, street, house 3
    for i in 0..8 { at(p, "north/plank_walk", -31.2 - 5. * i as f32, -387.5, DECK, W, WHITE) } for i in 0..8 { at(p, "north/plank_walk", -83.9 - 5. * i as f32, -387.5, DECK, if i == 4 { E } else { W }, WHITE) } at(p, "north/plank_steps", -123.2, -387.5, DECK, E, WHITE);
    // branch over the square to the south door of house 6
    for i in 0..5 { at(p, "north/plank_walk", -102.5, -390.9 - 5. * i as f32, DECK, 0., WHITE) } at(p, "north/plank_steps", -102.5, -415.3, DECK - 0.05, S, WHITE); at(p, "north/plank_walk", -102.5, -418.6, 20.06, 0., WHITE);
    // planks from house to house along the west row, through the end doors
    for z in [-377.5, -397.5, -417.5] { at(p, "north/plank_walk", -127.5, z, 20.06, 0., WHITE) }
    // street lamps on both kerbs: posts drowned, lanterns just clear of the water. Each stands on a brick pier 6 m long, top inside the foot of the lamp, bottom at 11: the street lies at 15.9, its south end near 15
    for (x, z) in [(-122.4, -352.), (-107.6, -364.), (-122.4, -378.), (-107.6, -396.), (-122.4, -408.), (-107.6, -418.), (-122.4, -438.), (-107.6, -448.)] { at(p, "clutter/lamp_post", x, z, STREET + 1.4, if x < -115. { E } else { W }, WHITE); p.props.push(Prop { mesh: "kit/brick/corner".into(), p: vec2(x, z), y: Y::Abs(STREET - 4.8), yaw: 0., scale: 1.5, tint: WHITE, r: 0.0 }) }
    at(p, "clutter/boat_small", -84.5, -393.5, WATER - 0.25, 0.5, mesh::rgb(CORAL)); at(p, "clutter/boat_small", -116.5, -343., WATER - 0.25, 2.1, mesh::rgb(TEAL));
    for (k, x, z, y, w) in [(LootKind::Chest, -78.4, -385.6, 29.6, 0.8), (LootKind::Chest, -72.5, -390.6, 21.2, 2.4), (LootKind::Floor, -131., -366., 20., 0.), (LootKind::Floor, -99., -371., 20., 1.), (LootKind::Floor, -128., -407., 20., 2.), (LootKind::AmmoBox, -99., -426., 20., 0.), (LootKind::Floor, -99., -447., 20., 0.4)] { loot(p, k, x, z, y, w) }
}
/// The brick road: an old cart road cut straight through the birches at the tower, so that the drivers could steer by the fire. Emberside, shore, keeper's walk, dam. The keeper's path does the same from the north road.
fn cart_road(p: &mut Plan) {
    let (a, b) = (vec2(-10., -650.), vec2(-48.9, -490.)); let mut pts: Vec<Vec2> = (0..=8).map(|i| a.lerp(b, i as f32 / 8.)).collect(); pts.extend([vec2(-37., -468.), vec2(-26., -436.), vec2(-22., -400.), vec2(-20., -360.), vec2(-18., -325.), vec2(-14., -305.)]);
    let road = |pts: Vec<Vec2>, half: f32, name: &str| Road { pts, half, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: true, name: name.into() }; p.roads.push(road(pts, 1.8, "brick road")); let (c, d) = (vec2(-27.6, -387.5), vec2(124., -385.)); p.roads.push(road(vec![c, c.lerp(d, 0.25), c.lerp(d, 0.5), c.lerp(d, 0.75), d], 1.35, "keeper's path"));
    // the rides: no tree in the line of sight, stumps and a few forgotten logs along the edge
    for (a, b, r, k) in [(a, vec2(-52., -478.), 6.5, 0), (c, vec2(112., -385.2), 5.0, 100)] { let n = (a.distance(b) / 5.) as i32; let dir = (b - a).normalize(); for i in 0..=n { let q = a + dir * (i as f32 * 5.); p.clear.push((q, r)); let h = |j: i32| math::hash2(i + k, j, 311); if i < 2 || h(0) > 0.5 { continue } let side = if h(1) > 0.5 { 1. } else { -1. }; let e = q + dir.perp() * side * (r - 1.6 + 1.4 * h(2)); let log = h(3) > 0.8; if WORKS.iter().any(|w| vec2(w.1, w.2).distance(e) < w.4 + 1.2) { continue } p.props.push(Prop { mesh: if log { "nature/log_a" } else { "nature/stump_a" }.into(), p: e, y: Y::Ground, yaw: if log { (-dir.x).atan2(-dir.y) + 0.3 * (h(4) - 0.5) } else { h(4) * 6.28 }, scale: 0.8 + 0.35 * h(5), tint: WHITE, r: 0.8 }) } }
}
/// The keeper's landing, head of the walk (the brick road crosses it at x -23..-19.5 and stays clear): field stone to the south, the last bricks and cordwood to the north, his barrow, his mailbox, his second boat on the bank.
fn landing(p: &mut Plan) {
    let mut put = |m: &str, x: f32, z: f32, yaw: f32, r: f32, t: [u8; 3]| p.props.push(Prop { mesh: m.into(), p: vec2(x, z), y: Y::Ground, yaw, scale: 1.0, tint: t, r });
    for (x, z) in [(-27.4, -384.9), (-27.4, -390.0)] { put("clutter/lamp_post", x, z, if z > -387. { N } else { S }, 0.3, WHITE) }
    for (i, (x, z)) in [(-25.2, -390.6), (-25.0, -392.2), (-18.1, -391.0), (-17.9, -392.6)].into_iter().enumerate() { put("north/brick_stack", x, z, 0.15 - 0.22 * i as f32, 0.9, WHITE) }
    put("clutter/wheelbarrow_loaded", -15.2, -389.4, 0.9, 0.8, WHITE); put("clutter/log_pile", -12.4, -391.2, E, 1.4, WHITE); put("clutter/mailbox", -24.9, -385.0, N, 0.3, mesh::rgb(CORAL)); put("clutter/bench", -16.2, -385.5, N, 0.9, WHITE); put("clutter/boat_small", -33.6, -379.6, 0.35, 2.2, mesh::rgb(CORAL));
    for i in 0..3 { let x = -6.4 - 4.8 * i as f32; put("clutter/wall_stone", x, -384.4, 0., 0.0, WHITE) }
    p.loot.push(LootAt { p: vec2(-15.4, -391.6), kind: LootKind::AmmoBox, yaw: 0., y: None });
}
/// The new brickworks: Quillhaven came up short, so Emberside digs clay again. Yard behind the inn and west of the cabins, drying rows and what fell off the carts along the road to the lake, a second drop on the keeper's path.
/// The walls round the camp are what is left of the old works wall, a ring about 60 m out, broken for its bricks. Every piece is cover (1.25 m and more). In the camp one within 12 m of any spot, along the road within 20 m (QA: `cover_gaps`). Mesh, x, z, yaw, free radius.
const WORKS: &[(&str, f32, f32, f32, f32)] = &[
    // between the cabins
    ("low_wall", -30., -701.5, 0.25, 2.7), ("brick_hack", -23., -711.2, 0.18, 3.2), ("brick_stack", -3., -707.4, 0.5, 1.0), ("brick_stack", -1.2, -708.2, 0.1, 1.0), ("low_wall", 25.5, -708.6, 3.0, 2.7), ("clay_cart", 22.5, -692.3, 0.9, 2.4), ("brick_hack", -16.4, -660.5, 1.45, 3.2), ("low_wall", -3.6, -647.5, 1.75, 2.7), ("brick_stack", 1.5, -676.5, 0.8, 1.0), ("low_wall", -24.5, -726.3, 1.5, 2.7), ("low_wall", 9., -724., 0.3, 2.7), ("brick_stack", -21., -674., 0.6, 1.0), ("brick_stack", 14.5, -667.5, 0.2, 1.0),
    // the yard behind the inn
    ("clamp", -19., -755.5, 0.12, 2.8), ("brick_hack", 3.5, -752.5, -0.15, 3.2), ("brick_stack", -8.5, -750.2, 0.3, 1.0), ("clay_cart", -34.5, -750., 2.3, 2.4), ("low_wall", 39., -747., -0.9, 2.7), ("brick_stack", 5.5, -775., 1.0, 1.0), ("low_wall", 41., -716., 1.4, 2.7), ("brick_hack", -56., -747., 0.2, 3.2), ("brick_stack", -52., -741., 1.1, 1.0),
    // the west yard, by the clay
    ("clamp", -83., -718., 1.5, 2.8), ("brick_hack", -79., -699., 1.62, 3.2), ("brick_hack", -83.5, -697., 1.55, 3.2), ("clay_cart", -96., -707., 0.4, 2.4), ("brick_stack", -74., -711., 0.2, 1.0), ("low_wall", -77., -680.5, -1.24, 2.7), ("low_wall", -72., -735., 0.98, 2.7), ("low_wall", -104., -722., 1.3, 2.7), ("brick_stack", -103., -692., 0.4, 1.0),
    // where the camp ends and the road begins
    ("low_wall", -59., -652., -0.68, 2.7), ("brick_stack", -41., -653.5, 0.7, 1.0), ("brick_hack", 20., -652.5, 0.3, 3.2), ("low_wall", 33., -668., 1.2, 2.7),
    // along the brick road, now one side, now the other
    ("brick_hack", -21.5, -632., 1.332, 3.2), ("clamp", -8.3, -629.5, 1.45, 2.8), ("low_wall", -33., -636., 0.5, 2.7), ("low_wall", -9., -612., 1.332, 2.7), ("brick_stack", -25., -607.5, 1.2, 1.0), ("brick_stack", -24.4, -605.6, 1.45, 1.0), ("clay_cart", -15.6, -596., -0.45, 2.4), ("brick_hack", -31.4, -585., 1.332, 3.2), ("low_wall", -20.6, -567., 1.332, 2.7), ("clamp", -38.4, -553., 1.332, 2.8), ("brick_stack", -26.6, -541., 1.1, 1.0), ("low_wall", -43.6, -530., 1.332, 2.7), ("brick_hack", -32.4, -513., 1.332, 3.2),
    // where it meets the lake
    ("low_wall", -22., -493., 0.7, 2.7), ("brick_stack", -9.5, -486., 0.4, 1.0), ("brick_stack", -44., -474., 0.9, 1.0), ("clay_cart", -19.5, -468., 0.3, 2.4), ("low_wall", -14.5, -441., 1.3, 2.7), ("low_wall", -27.5, -414.5, 1.5, 2.7),
    // the second drop, on the keeper's path
    ("low_wall", 15., -428., 0.5, 2.7), ("brick_stack", 11., -441., 0.9, 1.0), ("brick_stack", 55., -377., 0.6, 1.0), ("brick_stack", 21., -408., 0.3, 1.0), ("brick_stack", 22.6, -409., 0.7, 1.0), ("brick_hack", 58., -393.5, 0.05, 3.2), ("clay_cart", 77., -399., 1.9, 2.4), ("brick_stack", 98., -391.8, 0.2, 1.0), ("low_wall", 90., -414., -0.4, 2.7), ("low_wall", 64., -417., 1.1, 2.7)];
fn brickworks(p: &mut Plan) {
    for &(m, x, z, yaw, r) in WORKS { p.clear.push((vec2(x, z), r + 0.6)); p.props.push(Prop { mesh: format!("north/{m}"), p: vec2(x, z), y: match m { "brick_hack" | "low_wall" => Y::Span, "clay_cart" => Y::Tilt, _ => Y::Ground }, yaw, scale: 1.0, tint: WHITE, r }) }
    for (m, x, z, yaw) in [("clutter/wheelbarrow_loaded", -14.6, -757.6, 2.0), ("clutter/log_pile", -24.6, -757., 1.6), ("clutter/wheelbarrow_loaded", -80.6, -723.4, 0.7), ("clutter/log_pile", -87.6, -714., 0.1)] { p.props.push(Prop { mesh: m.into(), p: vec2(x, z), y: Y::Ground, yaw, scale: 1.0, tint: WHITE, r: 1.2 }) }
}
/// Dam and gatehouses. Whoever holds the crest holds the only dry crossing in the north.
fn sluicegate(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Sluicegate", -95., -290., 24., 95., true, seed);
    s.pad(86., -36., 17., 17., 16.); s.pad(-84., 6., 15., 13., 14.); s.pave(70., -50., 102., -20., Cover::Gravel);
    s.bld(82., -45., 1, Bld::new("brick", Use::Office, 3, 3, 4, Roof::Flat).roof_access().accent(CORAL).tint(0xFFF0E0)); s.bld(97., -33., 1, Bld::new("brick", Use::Garage, 3, 2, 1, Roof::Gable)); s.bld(-86., 7., 0, Bld::new("brick", Use::Lab, 4, 3, 2, Roof::Flat).roof_access().accent(TEAL)); s.stores(76., -26.); s.tint("van", 88., -22., E, mesh::rgb(TEAL)); s.stores(-74., -3.);
    // the last bricks still wait on the crest, chest-high cover every 15 m; the notice stands at the open bay of the parapet
    for (i, x) in [-58., -41., -9., 7., 24., 40., 57.].into_iter().enumerate() { let z = if i % 2 == 0 { -18.7 } else { -11.6 }; s.put("north/brick_stack", x, z, 0.1 + i as f32, Y::Ground, 1.0, WHITE); if i % 3 != 1 { s.put("north/brick_stack", x + 1.5, z + 0.15, 0.2 - i as f32 * 0.9, Y::Ground, 1.0, WHITE) } }
    for (i, (x, z)) in [(-15.2, -18.9), (-13.6, -18.75), (-14.5, -17.4)].into_iter().enumerate() { s.put("north/brick_stack", x, z, 0.12 - 0.3 * i as f32, Y::Ground, 1.0, WHITE) }
    s.put("north/moved_board", -23.3, -20.4, S + 0.12, Y::Ground, 1.0, WHITE); s.tint("car_pickup", 32., -17.8, E, mesh::rgb(CORAL)); s.loot(LootKind::Chest, -38., -18.6, S); s.loot(LootKind::Floor, 25.5, -13., 0.);
}

/// Everything this region puts on the island. Old places until the Island director switches to `region_new`. `quillhaven` and `gritstone` are called by region `quill`.
pub fn region(p: &mut Plan, seed: u64) {
    super::upland::emberside(p, seed);
    super::upland::sluicegate(p, seed);
}
/// The new layout, not switched on yet: the street of water, the Stay-Lit and the dam. Emberside is still the old camp.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) {
    super::upland::emberside(p, seed);
    sluicegate(p, seed);
    underquill(p);
    brickworks(p);
    cart_road(p);
    landing(p);
}
/// Harvest, surface and solidity of this region's own meshes (`north/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    let h = |res, hp, y| Some(Harvest { res, hp, yield_: y }); let i = |harvest, surface, solid| Some(Info { harvest, surface, solid });
    match name { "stay_lit" | "stay_lit_rooms" => i(None, Surface::Brick, true), "brick_stack" => i(h(Resource::Brick, 210., 34), Surface::Brick, true), "clamp" => i(h(Resource::Brick, 420., 60), Surface::Brick, true), "low_wall" => i(h(Resource::Brick, 240., 34), Surface::Brick, true), "brick_hack" => i(h(Resource::Brick, 210., 26), Surface::Dirt, true), "clay_cart" => i(h(Resource::Wood, 210., 30), Surface::Wood, true), "hearth_stack" => i(None, Surface::Brick, true), "plank_walk" | "plank_steps" => i(None, Surface::Wood, true), "truss" => i(h(Resource::Wood, 160., 24), Surface::Wood, true), "moved_board" => i(h(Resource::Metal, 90., 12), Surface::Metal, true), n if n.starts_with("no_") => i(None, Surface::Metal, false), _ => None }
}
