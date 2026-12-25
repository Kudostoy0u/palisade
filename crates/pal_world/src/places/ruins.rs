//! What is left of six brick houses, each with one thing in it that people tell each other about, and a fisherman's house by the river.
//! Places and stories: Island director, 24 Dec. The walls are kit panels set by hand, so every ruin looks the way it was meant to;
//! the older ruins of `sites.rs` break by rule (`building.rs`, `broken_tops`). [`RUINS_ON`] switches both.
use super::*;

/// Broken walls, heaps of brick and the six new ruins. Off: walls end in clean edges and the six places stay meadow.
pub const RUINS_ON: bool = true;

/// Three by two floor panels. Local metres: x -5..10, z -5..5, the open side toward local -Z; `turn` as in `sites_data.rs`.
struct Ruin<'a> { s: Site<'a>, f: Frame, finish: &'static str }
impl<'a> Ruin<'a> {
    #[allow(clippy::too_many_arguments)]
    fn new(p: &'a mut Plan, name: &str, x: f32, z: f32, y: f32, turn: u8, finish: &'static str, seed: u64) -> Self {
        let s = Site::new(p, name, x, z, y, 14.0, false, seed); let mut r = Ruin { s, f: Frame { c: Vec2::ZERO, q: turn }, finish };
        let (a, b) = (r.f.at(-7.0, -7.0), r.f.at(12.0, 7.0)); r.s.pad((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, (b.0 - a.0).abs() * 0.5, (b.1 - a.1).abs() * 0.5, 8.0);
        let (lo, hi) = (r.s.w(a.0, a.1), r.s.w(b.0, b.1)); r.s.p.claim("ruin", lo, hi, false); r }
    fn put(&mut self, m: &str, x: f32, z: f32, yaw: f32, y: Y) { let q = self.f.at(x, z); self.s.put(m, q.0, q.1, self.f.yaw(yaw), y, 1.0, WHITE) }
    /// Furniture and anything else that stands on the floor, `up` metres above it.
    fn on(&mut self, m: &str, x: f32, z: f32, yaw: f32, up: f32) { let y = self.s.y + up; self.put(m, x, z, yaw, Y::Abs(y)) }
    fn kit(&mut self, part: &str, x: f32, z: f32, yaw: f32, up: f32) { let name = format!("kit/brick/{part}{}", self.finish); self.on(&name, x, z, yaw, up) }
    fn floor(&mut self, cells: &[(i32, i32)]) { for (i, j) in cells { let (x, z) = (*i as f32 * 5.0 - 2.5, *j as f32 * 5.0 - 2.5); self.on("kit/brick/foundation", x, z, 0.0, -0.05); self.on("kit/brick/floor", x, z, 0.0, 0.0) } }
    /// Panel number `i` of a side (0 front, 1 left, 2 back, 3 right), counted along +x or +z. Broken ones get their heap outside.
    fn wall(&mut self, side: u8, i: i32, part: &str) {
        let t = i as f32 * 5.0 - 2.5; let (x, z) = match side { 0 => (t, -5.0), 1 => (-5.0, t), 2 => (t, 5.0), _ => (10.0, t) }; let yaw = side as f32 * W; self.kit(part, x, z, yaw, 0.0);
        if part.starts_with("wall_ruin") { let r = Quat::from_rotation_y(yaw); let o = r * vec3(if part == "wall_ruin_a" { 1.1 } else { 0.0 }, 0.0, -0.95); self.kit("ruin_heap", x + o.x, z + o.z, yaw, -0.12) } }
    fn corner(&mut self, x: f32, z: f32) { self.kit("corner", x, z, 0.0, 0.0) }
    fn loot(&mut self, kind: LootKind, x: f32, z: f32, yaw: f32) { let q = self.f.at(x, z); let p = self.s.w(q.0, q.1); let y = Some(self.s.y + 0.05); let yaw = self.f.yaw(yaw); self.s.p.loot.push(LootAt { p, kind, yaw, y }) }
    /// The garden wall that outlived the house, and a tree that has the place to itself.
    fn garden(&mut self, a: (f32, f32), b: (f32, f32), tree: (&str, f32, f32)) { let (a, b) = (self.f.at(a.0, a.1), self.f.at(b.0, b.1)); self.s.fence("wall_stone", 5.0, a, b, &[]); self.put(tree.0, tree.1, tree.2, tree.1, Y::Ground) }
}
const ALL: [(i32, i32); 6] = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)];

pub fn all(p: &mut Plan, seed: u64) { if RUINS_ON { bathroom(p, seed); dinner(p, seed); reading_room(p, seed); kitchen(p, seed); door(p, seed); bedroom(p, seed) } if sites::THATCH_ON { fisherman(p, seed) } }

/// A tub, a lamp and a towel under the open sky.
fn bathroom(p: &mut Plan, seed: u64) { let mut r = Ruin::new(p, "Ruin 1", 28., 580., 10.2, 1, ".b", seed); r.floor(&ALL);
    r.on("clutter/bathtub", 2.5, 0.2, 0.0, 0.0); r.on("clutter/floor_lamp", 4.1, 0.7, 0.0, 0.0); r.on("clutter/towel", 2.4, -1.5, 0.12, 0.01);
    r.corner(-5., 5.); r.wall(1, 1, "wall_ruin_a"); r.garden((-10., 9.), (5., 9.), ("nature/birch_a", -8.6, 4.6));
    r.loot(LootKind::Floor, 5.6, -2.4, 0.); r.loot(LootKind::AmmoBox, 8.2, 3.6, S) }
/// The table is still laid for six; the house round it is gone.
fn dinner(p: &mut Plan, seed: u64) { let mut r = Ruin::new(p, "Ruin 2", -330., 644., 10.2, 3, "", seed); r.floor(&ALL);
    r.on("clutter/table", 1.65, 0., 0., 0.); r.on("clutter/table", 3.35, 0., 0., 0.);
    for (i, (x, back, turn)) in [(1.1f32, 0.95f32, 0.05f32), (2.5, 1.25, -0.25), (3.9, 0.98, 0.08), (1.0, 1.05, 0.10), (2.6, 0.96, -0.04), (4.3, 1.7, 0.75)].into_iter().enumerate() { let far = i < 3; r.on("clutter/chair", x, if far { back } else { -back }, turn + if far { N } else { S }, 0.) }
    for (x, z) in [(1.2, 0.2), (2.4, -0.22), (3.7, 0.24)] { r.on("clutter/bottle", x, z, 0., 0.765) } for (x, z) in [(1.9, -0.18), (3.1, 0.12), (4.0, -0.2)] { r.on("clutter/tin", x, z, 0., 0.765) }
    r.corner(-5., 5.); r.wall(1, 1, "wall_ruin_a"); r.garden((-10., -9.), (5., -9.), ("nature/oak_young", 8.2, 9.4)); r.loot(LootKind::Chest, 8.6, 3.9, N) }
/// One wall stands, full of books from end to end.
fn reading_room(p: &mut Plan, seed: u64) { let mut r = Ruin::new(p, "Ruin 3", 424., 710., 9.0, 2, ".c", seed); r.floor(&ALL);
    r.corner(10., 5.); r.wall(2, 2, "wall"); r.wall(2, 1, "wall"); r.wall(2, 0, "wall_ruin_a");
    for k in 0..12 { r.on("clutter/bookshelf", 9.1 - k as f32 * 1.12, 4.55, N, 0.) } r.on("clutter/rug", 2.6, 1.2, 0.1, 0.01); r.on("clutter/armchair", 3.2, 1.6, 0.5, 0.); r.on("clutter/floor_lamp", 1.7, 2.3, 0., 0.);
    r.garden((-10., -8.), (0., -8.), ("nature/oak_a", -9.4, 5.0)); r.loot(LootKind::Chest, 8.7, 0.9, W) }
/// Stove, sink and fridge along the only wall; a sunflower has moved into the stove.
fn kitchen(p: &mut Plan, seed: u64) { let mut r = Ruin::new(p, "Ruin 4", 782., 490., 7.8, 3, ".d", seed); r.floor(&ALL);
    r.corner(10., 5.); r.wall(2, 2, "wall_window"); r.wall(2, 1, "wall_ruin_b"); r.wall(2, 0, "wall_ruin_a");
    r.on("clutter/fridge", 5.6, 4.35, N, 0.); r.on("clutter/sink", 4.5, 4.45, N, 0.); r.on("clutter/stove", 3.4, 4.38, N, 0.); r.on("clutter/counter", 1.9, 4.38, N, 0.);
    let q = r.f.at(3.4, 4.3); let (y, yaw) = (r.s.y + 0.62, r.f.yaw(0.)); r.s.put("nature/crop_sunflower_s", q.0, q.1, yaw, Y::Abs(y), 0.55, WHITE);
    r.garden((-9., -9.), (6., -9.), ("nature/poplar_young", -8.0, 3.0)); r.loot(LootKind::Chest, 8.6, 2.2, W) }
/// A closed door with nothing to the left and nothing to the right. The path goes through all the same.
fn door(p: &mut Plan, seed: u64) { let mut r = Ruin { s: Site::new(p, "Ruin 5", -160., -138., 27.4, 14.0, false, seed), f: Frame { c: Vec2::ZERO, q: 0 }, finish: "" }; r.s.pad(0., 0., 4.5, 4.0, 9.0); let (lo, hi) = (r.s.w(-4.5, -4.), r.s.w(4.5, 4.)); r.s.p.claim("ruin", lo, hi, false);
    r.kit("wall_door", 0., 0., 0., 0.); r.kit("door_panel", -0.63, 0., 0., 0.); r.corner(-2.5, 0.); r.corner(2.5, 0.); r.kit("ruin_heap", -4.0, -0.2, 0.3, -0.12); r.kit("ruin_heap", 4.1, 0.3, 2.9, -0.12);
    r.s.pave(-0.9, -13., 0.9, 13., Cover::Dirt); r.garden((-13., 6.), (-3., 6.), ("nature/oak_b", 7.5, 6.5)); r.loot(LootKind::Floor, 2.6, 2.6, 0.); r.loot(LootKind::Floor, -2.8, -2.8, 0.) }
/// A bed, a lamp, and the whole sea where the wall was.
fn bedroom(p: &mut Plan, seed: u64) { let mut r = Ruin::new(p, "Ruin 6", -186., 816., 19.0, 2, ".b", seed); r.floor(&ALL);
    r.corner(10., 5.); r.wall(2, 2, "wall"); r.wall(2, 1, "wall_ruin_b"); r.wall(2, 0, "wall"); r.corner(-5., 5.); r.wall(1, 1, "wall_ruin_a");
    r.on("clutter/bed", 2.5, 3.6, N, 0.); r.on("clutter/floor_lamp", 4.0, 4.3, 0., 0.); r.on("clutter/rug", 2.5, 1.0, 0.05, 0.01);
    r.garden((-10., 9.), (5., 9.), ("nature/birch_b", 12.6, 8.4)); r.loot(LootKind::Chest, -4.3, 2.4, E) }

/// Reed roof, boat on the shore, and two armchairs that look at each other across the river.
fn fisherman(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Fisherman's house", 112., 262., 2.0, 14.0, false, seed); s.pad(0., 0., 7.0, 7.0, 7.0);
    s.bld(0., 0., 1, Bld::new("cabin", Use::Cabin, 2, 2, 1, Roof::Gable).tint(CREAM).roof_style("thatch"));
    s.put("boat_small", -9.5, 9.0, 0.9, Y::Tilt, 1.0, mesh::rgb(TEAL)); s.prop("armchair", -9.0, -3.0, W); s.prop("barrel", -6.6, 5.4, 0.); s.prop("crate_wood", -6.8, -6.4, 0.3); s.prop("armchair", -66.0, -3.0, E); s.loot(LootKind::Floor, -8.0, 1.5, 0.) }
