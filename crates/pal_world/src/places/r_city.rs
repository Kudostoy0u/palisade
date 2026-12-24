//! Region `city`: Carillon grown into a city. Area (x; z): 0..340; -170..170. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//! The ground climbs, the roofs do not: every roof stands at `LEVEL`, terraces of the tram street rise 4 m at a time, so blocks get a storey shorter
//! uphill and the roofs join into one street. Everything from `BAND` up is closed (one 5 x 16 m front per bay); below it you can go in.
use super::{AMBER, CORAL, TEAL};
use crate::out::Info;
use crate::plan::*;
use pal_core::*;

/// Every roof, the coral band under it and the rail of the Four Stakes.
const LEVEL: f32 = 44.0;
/// Foot of the closed storeys.
const BAND: f32 = 28.0;
const ROSE: u32 = 0xC07A60; const BUFF: u32 = 0xDDBB8E; const PLUM: u32 = 0x94616A; const MILK: u32 = 0xEADCC0;
const NONE: &str = "";

/// Everything this region puts on the island: the old town, until the new street has been walked and measured.
pub fn region(p: &mut Plan, seed: u64) { super::inland::carillon(p, seed) }
/// The tram street slice. Not called yet.
#[allow(dead_code)]
pub fn region_new(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Carillon", 60., -30., 20., 110., true, seed); s.c = Vec2::ZERO; // world coordinates from here on
    ground(&mut s); street(&mut s); stakes(&mut s); print_works(&mut s); station(&mut s);
    // country roads were drawn for the old town: lead them to the new streets
    for r in &mut s.p.roads { match r.name.as_str() { "bay road" => if let Some(q) = r.pts.last_mut() { *q = vec2(140., -30.) }, "north road" => { r.pts.insert(0, vec2(110., -88.)) } "russet road" => { r.pts.insert(0, vec2(110., 30.)) } _ => {} } }
}

/// Terraces at 16, 20 and 24 m; only the tram street slopes, one storey in 20 m, laid as 1 m strips so the terrain follows exactly.
fn ground(s: &mut Site) {
    let mut rect = |x0: f32, z0: f32, x1: f32, z1: f32, y: f32, blend: f32| s.pad_y((x0 + x1) * 0.5, (z0 + z1) * 0.5, (x1 - x0) * 0.5, (z1 - z0) * 0.5, blend, y);
    rect(-26., -90., 40.4, 32., 16., 13.); rect(40.5, -90., 100.4, 32., 20., 13.); rect(100.5, -90., 142., 32., 24., 13.);
    for (x0, y) in [(40, 16.0f32), (100, 20.0)] { for i in 1..20 { let x = (x0 + i) as f32; rect(x - 0.45, -40.2, x + 0.45, -19.8, y + 0.2 * i as f32, 0.0) } }
    s.pave(-25., -40., 142., -20., Cover::Asphalt); for (a, b) in [(40., 60.), (100., 120.)] { s.pave(a, -88., b, -40., Cover::Asphalt); s.pave(a, -20., b, 30., Cover::Asphalt) } s.pave(-6., -88., 0., 30., Cover::Gravel); s.pave(0., -90., 40., -85., Cover::Gravel);
    s.p.claim("city", vec2(-30., -95.), vec2(145., 40.), false);
}
/// Surface height of the tram street.
fn grade(x: f32) -> f32 { if x < 40. { 16. } else if x < 60. { 16. + (x - 40.) * 0.2 } else if x < 100. { 20. } else if x < 120. { 20. + (x - 100.) * 0.2 } else { 24. } }
fn climbs(x: f32) -> bool { (40. ..60.).contains(&x) || (100. ..120.).contains(&x) }

fn street(s: &mut Site) {
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| s.put(m, x, z, yaw, Y::Abs(y), 1.0, WHITE);
    let mut x = -15.0; while x < 140. { abs(s, if climbs(x) { "city/street_up" } else { "city/street" }, x, -30., 0., grade(x) - 0.08); x += 10. }
    let mut x = -17.5; while x < 140. { let up = climbs(x); let m = if up { "city/pavement_up" } else { "city/pavement" }; abs(s, m, x, -38., if up { 0. } else { S }, grade(x)); abs(s, m, x, -22., 0., grade(x)); x += 5. }
    // cross streets stand on the upper terrace: walls and steps where the hill leaves them, promenade behind
    for (x0, y) in [(40., 16.0f32), (100., 20.0)] { for (z, yaw, out) in [(-40., S, -1.0f32), (-20., N, 1.0)] { abs(s, "city/terrace", x0 + 5., z, yaw, y); abs(s, "city/steps", x0 + if x0 > 50. { 17. } else { 15. }, z, yaw, y);
        for i in 0..4 { abs(s, "city/pavement", x0 + 2.5 + 5. * i as f32, z + out * 2.35, if out < 0. { N } else { S }, y + 4.0) } } }
    // poles, trees and things to stand behind, never more than 18 m apart
    for x in [-12., 8., 28., 48., 68., 88., 126.] { abs(s, "city/tram_poles", x, -30., 0., grade(x)) }
    for x in [-7., 2., 14.5, 34., 64., 74., 82., 94., 132.] { for z in [-36.9, -23.1] { abs(s, "city/tree_box", x + if z < -30. { 0. } else { 2.4 }, z, 0., grade(x)) } }
    abs(s, "city/kiosk", 21., -37.2, S, 16.); abs(s, "city/kiosk", 78.5, -23.2, N, 20.); abs(s, "city/tram", 107.6, -28.4, 0., 0.0); if let Some(t) = s.p.props.last_mut() { t.y = Y::Span }
    for (m, x, z, yaw) in [("bench", 5.5, -36.7, S), ("bench", 31., -36.7, S), ("bench", 24.5, -23.2, N), ("bench", 70., -36.7, S), ("trash_can", 24., -36.6, 0.), ("mailbox", 10.6, -23.4, N), ("planter", 18., -23.3, 0.), ("planter", 38., -36.8, 0.), ("trash_can", 86., -23.3, 0.), ("planter", 91., -36.8, 0.), ("crate_stack", 13., -40.8 + 2.2, 0.2)] { let m = format!("clutter/{m}"); abs(s, &m, x, z, yaw, grade(x)) }
    s.put("clutter/van", 34.5, -33.6, E + 0.12, Y::Abs(15.93), 1.0, mesh::rgb(TEAL)); s.put("clutter/car_pickup", 76., -25.6, W - 0.08, Y::Abs(19.93), 1.0, mesh::rgb(AMBER)); s.put("clutter/market_stall", 27.5, -37.6, S, Y::Abs(16.), 1.0, mesh::rgb(CORAL));
}

/// The tower: our own mark, four stakes and a rail, with the tram running through it.
fn stakes(s: &mut Site) {
    let (x, z, y) = (110., -30., 20.0f32); let mut put = |m: &str, dz: f32, yaw: f32, h: f32| s.put(m, x, z + dz, yaw, Y::Abs(y + h), 1.0, WHITE); put("city/stakes", 0., 0., 0.);
    put("city/bell", -13.75, 0.0, 20.8); put("city/bell_up", -13.75, 0.0, 34.6); put("city/bell_up", 0.0, 0.0, 24.6 - 0.2 + 0.4); put("city/bell", 13.75, 0.0, 19.2);
    s.p.loot.push(LootAt { p: vec2(x, -30. + 12.), kind: LootKind::Floor, yaw: 0., y: Some(LEVEL) });
}

/// A block built by hand from 5 m cells. `cut(i, j)` = not built (court or set-back).
struct Block { x: f32, z: f32, nx: i32, nz: i32, y: f32, cut: fn(i32, i32) -> bool }
/// One outside edge of a block: cell, side (0 N, 1 W, 2 S, 3 E), middle of the wall, yaw, and whether it looks into the court.
#[derive(Clone, Copy)]
struct Edge { i: i32, j: i32, side: u8, x: f32, z: f32, yaw: f32, court: bool }
impl Block {
    fn has(&self, i: i32, j: i32) -> bool { i >= 0 && j >= 0 && i < self.nx && j < self.nz && !(self.cut)(i, j) }
    fn at(&self, i: i32, j: i32) -> (f32, f32) { (self.x + 5. * i as f32 + 2.5, self.z + 5. * j as f32 + 2.5) }
    fn cells(&self) -> Vec<(i32, i32)> { (0..self.nz).flat_map(|j| (0..self.nx).map(move |i| (i, j))).filter(|c| self.has(c.0, c.1)).collect() }
    fn edges(&self) -> Vec<Edge> { let mut v = vec![]; for (i, j) in self.cells() { let (x, z) = self.at(i, j); for (side, (a, b)) in [(0, -1), (-1, 0), (0, 1), (1, 0)].into_iter().enumerate() { if self.has(i + a, j + b) { continue } let court = i + a >= 0 && j + b >= 0 && i + a < self.nx && j + b < self.nz; v.push(Edge { i, j, side: side as u8, x: x + 2.5 * a as f32, z: z + 2.5 * b as f32, yaw: side as f32 * W, court }) } } v }
    /// Grid points where the outline turns; `outer` = the convex ones away from the court.
    fn corners(&self) -> Vec<(f32, f32, bool)> { let mut v = vec![]; for j in 0..=self.nz { for i in 0..=self.nx { let q = [self.has(i - 1, j - 1), self.has(i, j - 1), self.has(i - 1, j), self.has(i, j)]; let n = q.iter().filter(|b| **b).count(); if n == 1 || n == 3 || (n == 2 && q[0] == q[3]) { v.push((self.x + 5. * i as f32, self.z + 5. * j as f32, n == 1)) } } } v }
}
fn kit(s: &mut Site, part: &str, x: f32, z: f32, yaw: f32, y: f32) { if part != NONE { let m = if part.contains('/') { part.to_string() } else { format!("kit/brick/{part}") }; s.put(&m, x, z, yaw, Y::Abs(y), 1.0, WHITE) } }

/// What a block is made of below the band; everything above it is the same for all.
struct Look2<'a> { /// wall part for a storey of an edge ("" = open)
    wall: &'a dyn Fn(&Edge, i32) -> &'static str, /// is there a floor at the foot of this storey, and which part with which yaw
    floor: &'a dyn Fn(i32, i32, i32) -> (&'static str, f32), /// closed front of a bay and its colour
    front: &'a dyn Fn(&Edge) -> (&'static str, u32) }
fn raise(s: &mut Site, b: &Block, l: &Look2) {
    let storeys = ((BAND - b.y) / 4.).round() as i32;
    for e in b.edges() { for n in 0..storeys { kit(s, (l.wall)(&e, n), e.x, e.z, e.yaw, b.y + 4. * n as f32) } let (m, c) = (l.front)(&e); s.put(m, e.x, e.z, e.yaw, Y::Abs(BAND), 1.0, mesh::rgb(c)) }
    for (i, j) in b.cells() { let (x, z) = b.at(i, j); for n in 0..storeys { let (m, yaw) = (l.floor)(i, j, n); kit(s, m, x, z, yaw, b.y + 4. * n as f32); if n == 0 && m != NONE { kit(s, "foundation", x, z, 0., b.y - 0.05) } } kit(s, "floor", x, z, 0., BAND); kit(s, "roof_flat", x, z, 0., LEVEL - 0.25) }
    for (x, z, outer) in b.corners() { for n in 0..storeys { kit(s, "corner", x, z, 0., b.y + 4. * n as f32) } if outer { s.put("city/quoin", x, z, 0., Y::Abs(BAND), 1.0, WHITE) } }
}
const FLOOR: (&str, f32) = ("floor", 0.); const VOID: (&str, f32) = (NONE, 0.);

/// Print works: the south wing is one machine hall three storeys high behind glass, the web still threaded. Dock in the west at street level, door in the east one storey up.
fn print_works(s: &mut Site) {
    let b = Block { x: 0., z: -85., nx: 8, nz: 9, y: 16., cut: |i, j| (2..6).contains(&i) && (2..7).contains(&j) };
    let wall = |e: &Edge, n: i32| -> &'static str { match (e.court, e.side) {
        (false, 2) => if (1..7).contains(&e.i) { if n == 0 { "city/hall_window" } else { NONE } } else if n == 0 { "wall_door.b" } else { "wall_window.b" },
        (false, 1) => match (e.j, n) { (3, 0) | (5, 0) => "wall_wide.b", (1, 0) => "wall_door.b", (_, 0) => "wall_window.b", _ => "wall_window2.b" },
        (false, 3) => match (e.j, n) { (_, 0) => "wall.b", (2, 1) | (7, 1) => "wall_door.b", (4, 1) => "wall_wide.b", _ => "wall_window2.b" },
        (false, _) => if (e.i + n) % 2 == 0 { "wall_window.b" } else { "wall_window2.b" },
        _ => match (e.i, e.j, n) { (1, 4, 0) | (6, 4, 0) | (3, 1, 0) | (4, 7, 0) => "wall_door.b", (3, 7, 0) => "wall_wide.b", (_, _, 0) => "wall_window.b", _ => "wall_window2.b" } } };
    let floor = |i: i32, j: i32, n: i32| -> (&'static str, f32) { let hall = (1..7).contains(&i) && j >= 7; match n { 0 => FLOOR, 1 if hall && j == 8 => VOID, 2 if hall => VOID, 1 if (i, j) == (0, 3) => ("floor_stairwell", 0.), 2 if (i, j) == (7, 4) => ("floor_stairwell", 0.), _ => FLOOR } };
    let front = |e: &Edge| -> (&'static str, u32) { if e.court { return ("city/back", 0xCDA083) } match e.side { 2 => (["city/front_c", "city/front_c", "city/front_a", "city/front_b", "city/front_b", "city/front_a", "city/front_c", "city/front_c"][(e.i & 7) as usize], ROSE), 0 => ("city/front_c", ROSE), _ => (if e.j % 3 == 1 { "city/front_b" } else { "city/front_a" }, if e.j < 4 { BUFF } else { ROSE }) } };
    raise(s, &b, &Look2 { wall: &wall, floor: &floor, front: &front });
    // stairs: up to the gallery in the west wing, on to the third floor in the east
    let (x, z) = b.at(0, 3); kit(s, "stairs", x, z, 0., 16.); let (x, z) = b.at(7, 4); kit(s, "stairs", x, z, 0., 20.);
    // the hall: two presses, gallery on the court side, rolls and bales
    for x in [12.5, 27.5] { s.put("city/press", x, -42.55, 0., Y::Abs(16.), 1.0, WHITE) } s.put("city/sign_press", 20., -40.55, S, Y::Abs(28.9), 1.0, WHITE);
    let inside = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(y), 1.0, WHITE);
    for (m, x, z, yaw, y) in [("crate_stack", 7., -48., 0.2, 16.), ("pallet", 20., -48.4, 0.1, 16.), ("barrel", 22.2, -48.8, 0., 16.), ("crate_wood", 32.8, -47.6, 0.4, 16.), ("desk", 3., -46., E, 16.), ("cabinet", 37., -49.3, S, 20.), ("desk", 37.2, -46., W, 20.), ("shelf_store", 2.6, -56.5, 0., 16.), ("crate_stack", 6.4, -61., 0., 16.), ("crate_wood", 7.2, -57.6, 0.5, 16.), ("bookshelf", 37., -79.2, S, 20.), ("table", 33., -80., 0.3, 20.), ("sofa", 13., -83.2, S, 20.), ("table", 22., -80., 0., 20.), ("cabinet", 5., -83.6, S, 20.), ("desk", 34., -66., W, 24.), ("bookshelf", 8.7, -70., E, 24.), ("crate_wood", 5., -47.3, 0.2, 20.)] { inside(s, m, x, z, yaw, y) }
    // court: fire stair to the roof street, dumpsters, a tree
    for n in 0..7 { s.put("city/fire_stair", 17., -51.6, 0., Y::Abs(16. + 4. * n as f32), 1.0, WHITE) } for (m, x, z, yaw) in [("dumpster", 27.5, -52., 0.), ("crate_stack", 12., -73., 0.3), ("pallet", 14.6, -73.2, 0.1), ("van", 23., -66., 0.3), ("barrel", 28.6, -73.6, 0.)] { inside(s, m, x, z, yaw, 15.95) } s.put("city/tree_box", 13., -62., 0., Y::Abs(15.95), 1.0, WHITE);
    // roof street: pavilions break the line at both ends of the front
    for (x, z) in [(5., -45.), (35., -45.), (35., -80.)] { s.put("city/pavilion", x, z, 0., Y::Abs(LEVEL), 1.0, WHITE) } roof_things(s, &[(14., -47.5, 0.), (25., -46.5, 1.), (5., -66., 0.), (34., -63., 1.)]);
    for (k, x, z, y) in [(LootKind::Chest, 33.5, -47.8, 16.), (LootKind::AmmoBox, 20., -49., 16.), (LootKind::Chest, 4., -80., 16.), (LootKind::Floor, 20., -47.5, 20.), (LootKind::AmmoBox, 30., -47.5, 20.), (LootKind::Floor, 35., -72., 20.), (LootKind::Floor, 6., -70., 24.), (LootKind::Chest, 36., -56., 24.), (LootKind::Floor, 20., -46., LEVEL), (LootKind::Floor, 20., -68., 15.95)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(y) }) }
}
/// Chimneys, coolers and aerials: cover on the roof street.
fn roof_things(s: &mut Site, at: &[(f32, f32, f32)]) { for (n, (x, z, k)) in at.iter().enumerate() { if *k < 0.5 { kit(s, "chimney", *x, *z, 0., LEVEL); kit(s, "aerial", x + 2.6, z + 1., 0.4, LEVEL) } else { kit(s, "cooler", *x, *z, n as f32, LEVEL); kit(s, "vent_roof", x - 2.4, z + 0.6, 0., LEVEL) } } }

/// Station hall: an arcade on the street, then one glass-roofed hall in the court where the trams end.
fn station(s: &mut Site) {
    let b = Block { x: 0., z: -20., nx: 8, nz: 9, y: 16., cut: |i, j| (2..6).contains(&i) && (2..7).contains(&j) };
    let track = |j: i32| (3..6).contains(&j);
    let wall = |e: &Edge, n: i32| -> &'static str { match (e.court, e.side) {
        (false, 0) => if n == 0 { "city/arcade" } else if n == 1 && (e.i == 3 || e.i == 4) { "wall_wide.c" } else { "wall_window2.c" },
        (false, 1) => match (e.j, n) { (0, 0) | (3..=5, 0) => "city/arcade", (_, 0) => "wall_window.c", _ => "wall_window2.c" },
        (false, 3) => match (e.j, n) { (_, 0) => "wall.c", (1, 1) | (6, 1) => "wall_door.c", (4, 1) => "wall_wide.c", _ => "wall_window2.c" },
        (false, _) => if n == 0 && (e.i == 1 || e.i == 6) { "wall_door.c" } else { "wall_window.c" },
        _ => match (e.side, n) { (2, 0) if e.j == 1 => "city/arcade", (3, 0) if track(e.j) => "city/arcade", (_, 0) => if e.j == 4 || e.i == 3 { "wall_door.c" } else { "wall_window2.c" }, (_, 1) if e.i == 4 && e.j == 1 => "wall_wide.c", _ => "wall_window2.c" } } };
    let floor = |i: i32, j: i32, n: i32| -> (&'static str, f32) { match n { 0 if i < 2 && track(j) => VOID, 1 if (i, j) == (7, 3) => ("floor_stairwell", 0.), 2 if (i, j) == (0, 2) => ("floor_stairwell", 0.), _ => FLOOR } };
    let front = |e: &Edge| -> (&'static str, u32) { if e.court { return ("city/back", 0xD9C39C) } match e.side { 0 => (["city/front_c", "city/front_c", "city/front_b", "city/front_a", "city/front_a", "city/front_b", "city/front_c", "city/front_c"][(e.i & 7) as usize], if (2..6).contains(&e.i) { MILK } else { BUFF }), 2 => ("city/front_a", BUFF), _ => (if e.j % 3 == 1 { "city/front_b" } else { "city/front_a" }, if e.j < 5 { BUFF } else { PLUM }) } };
    raise(s, &b, &Look2 { wall: &wall, floor: &floor, front: &front });
    let (x, z) = b.at(7, 3); kit(s, "stairs", x, z, 0., 16.); let (x, z) = b.at(0, 2); kit(s, "stairs", x, z, 0., 20.);
    // the shops of the arcade: glazed wall one bay in, the middle open to the hall
    for (i, m) in [(0, "wall_window2.c"), (1, "wall_door.c"), (6, "wall_door.c"), (7, "wall_window2.c")] { kit(s, m, 2.5 + 5. * i as f32, -15., 0., 16.) }
    for i in 0..5 { s.put("city/vault", 20., -7.5 + 5. * i as f32, 0., Y::Abs(BAND), 1.0, WHITE) } s.put("city/sign_station", 20., -20.55, N, Y::Abs(28.9), 1.0, WHITE);
    for x in [-5., 5., 15., 25.] { s.put("city/street", x, 2.5, 0., Y::Abs(15.93), 1.0, WHITE) } for i in 0..4 { let x = 12.5 + 5. * i as f32; for (z, yaw) in [(-5.5, S), (-8.2, S), (10.5, N), (13.2, N)] { s.put("city/pavement", x, z, yaw, Y::Abs(16.02), 1.0, WHITE) } }
    s.put("city/tram", 21., 4.1, 0., Y::Abs(15.95), 1.0, WHITE); s.put("city/kiosk", 26.5, -8., N, Y::Abs(16.02), 1.0, WHITE);
    for (m, x, z, yaw, y) in [("bench", 14., -8.6, 0., 16.02), ("bench", 18.5, -8.6, 0., 16.02), ("bench", 14., 13., S, 16.02), ("bench", 24., 13., S, 16.02), ("trash_can", 16.3, -8.6, 0., 16.02), ("planter", 11., -4.6, 0., 16.02), ("planter", 29., 9.4, 0., 16.02), ("counter", 3., -12.6, 0., 16.), ("shelf_store", 6.4, -11., W, 16.), ("counter", 36.5, -12.6, 0., 16.), ("shelf_store", 33., -11., E, 16.), ("crate_stack", 4., 22., 0.2, 16.), ("desk", 20., -17.8, N, 20.), ("bookshelf", 14., -10.6, S, 20.), ("sofa", 27., -10.8, S, 20.), ("table", 5., -16., 0.2, 20.), ("cabinet", 36., 23.6, S, 20.), ("desk", 20., 20., 0., 20.), ("bed", 5., 12., 0., 24.), ("crate_wood", 36., 10., 0.3, 24.)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(y), 1.0, WHITE) }
    for n in 0..7 { s.put("city/fire_stair", 20., 26.55, S, Y::Abs(16. + 4. * n as f32), 1.0, WHITE) }
    for (x, z) in [(5., -15.), (35., -15.), (5., 20.)] { s.put("city/pavilion", x, z, 0., Y::Abs(LEVEL), 1.0, WHITE) } roof_things(s, &[(14., -13., 1.), (24.5, -13., 0.), (5., 2., 1.), (35., 6., 0.)]);
    for (k, x, z, y) in [(LootKind::Chest, 37., -8., 16.), (LootKind::Floor, 20., -9.5, 16.02), (LootKind::AmmoBox, 11.5, 14., 16.02), (LootKind::Floor, 4., -17.5, 16.), (LootKind::Chest, 34., 21., 16.), (LootKind::Floor, 23., -13., 20.), (LootKind::AmmoBox, 36., -4., 20.), (LootKind::Chest, 5., 5., 24.), (LootKind::Floor, 14., 21., 24.), (LootKind::Floor, 20., -15.5, LEVEL)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(y) }) }
}

/// Harvest, surface and solidity of this region's own meshes (`city/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    use Surface as F; let i = |h: Option<(Resource, f32, u16)>, surface, solid| Some(Info { harvest: h.map(|(res, hp, yield_)| Harvest { res, hp, yield_ }), surface, solid });
    match name { "stakes" | "front_a" | "front_b" | "front_c" | "back" | "quoin" => i(None, F::Brick, true), "terrace" | "steps" | "street" | "street_up" | "pavement" | "pavement_up" | "arcade" | "hall_window" => i(None, F::Concrete, true), "pavilion" | "vault" | "fire_stair" => i(None, F::Metal, true), "bell" | "bell_up" => i(None, F::Metal, true),
        "tram" => i(Some((Resource::Metal, 900.0, 90)), F::Metal, true), "press" => i(Some((Resource::Metal, 1200.0, 110)), F::Metal, true), "canopy" | "tram_poles" => i(Some((Resource::Metal, 160.0, 20)), F::Metal, true), "tree_box" => i(Some((Resource::Wood, 200.0, 40)), F::Wood, true), "kiosk" => i(Some((Resource::Wood, 220.0, 30)), F::Wood, true), "sign_press" | "sign_station" => i(None, F::Metal, false), _ => None }
}
