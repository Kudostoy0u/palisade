//! Something to find in every big hall. `building.rs` and `rooms.rs` furnish the houses of the plan, room by room; blocks that a region builds from single kit pieces, and
//! floors wider than a room's furniture reaches, stayed bare (BASICS 166). This pass runs over the finished floors, whoever laid them.
//!
//! **How:** [`Floors`] reads kit floors, roofs and colliders back from the objects -> [`Floors::halls`] joins cells without a wall between them -> [`bays`] cuts what is larger than
//! 10 x 20 m into bays, each with a [`Kind`] of its own -> [`dress`] sets that kind's groups one by one and takes a group back if it narrows a way to less than 1.6 m.
//!
//! **Left alone:** halls that somebody dressed ([`BY_HAND`] and everything already filled to [`ENOUGH`] or holding more than [`FEW`] pieces), storeys without a floor or roof 4 m above them: only what has one counts as
//! indoors (`indoor_objects`) and is not drawn from the street. Same island, same furniture: no random stream,
//! only the place decides.
use crate::out::Out;
use pal_core::*;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Off = halls as before 24 December.
pub const HALLS_ON: bool = true;
/// Halls in Carillon's two blocks. Waits for the lighter street (Production, 24 December); `PAL_CITY_HALLS=1` turns them on for one run.
pub const CITY_ON: bool = false;
/// Where [`CITY_ON`] counts: corner and corner on the map.
const CITY: (Vec2, Vec2) = (vec2(0.0, -85.0), vec2(40.0, 25.0));
/// Halls dressed by hand: two corners on the map and the height of the floor.
const BY_HAND: &[(Vec2, Vec2, f32)] = &[(vec2(0.0, -85.0), vec2(40.0, -40.0), 16.0), (vec2(0.0, -20.0), vec2(40.0, 25.0), 16.0)];
/// Smallest hall in cells of 5 x 5 m: three are 75 m2, two only 50.
const SMALLEST: usize = 3;
/// Share of the floor that is taken in a hall nobody needs to help.
const ENOUGH: f32 = 0.12;
/// How many solid pieces from the regions' files a bay may hold and still count as bare. With more its designer has furnished it, however loosely (what the room plan of a house puts there does not count).
const FEW: usize = 11;
/// A bay with room for fewer things than this stays as it is.
const LEAST: usize = 4;
/// Side of the grid on which ways are checked, half of the way that stays open, and how much of the floor in front of a door stays free.
const RES: f32 = 0.25;
const WAY: f32 = 0.8;
/// The same for one person between the furniture, on the way to a chest or into a corner.
const SQUEEZE: f32 = 0.5;
const PORCH: f32 = 1.5;

/// What a hall is for.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Kind { Workshop, Sorting, Canteen, Store, Assembly }
impl Kind { pub const ALL: [Kind; 5] = [Kind::Workshop, Kind::Sorting, Kind::Canteen, Kind::Store, Kind::Assembly];
    /// How many of the first groups of its layout make it what it is; one of them has to stand (an assembly hall without a stage is a room with chairs).
    fn heart(self) -> usize { match self { Kind::Assembly => 1, Kind::Workshop => 4, _ => 6 } } }

/// A bay that was dressed, for tests and tools.
#[derive(Clone, Debug)]
pub struct Bay { pub kind: Kind, pub lo: Vec2, pub hi: Vec2, pub y: f32, /// indices into the island's objects
    pub objs: std::ops::Range<usize> }

type Cell = (i32, i32);
fn middle(c: Cell) -> Vec2 { vec2(c.0 as f32 + 0.5, c.1 as f32 + 0.5) * 5.0 }
fn cell(p: Vec3) -> Cell { ((p.x / 5.0).floor() as i32, (p.z / 5.0).floor() as i32) }
/// East, south, west, north.
const SIDES: [Cell; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// All kit floors of the island with a storey or a roof above them. Heights are in centimetres, so that they can be keys.
/// `solid` = what a walker on that floor can run into in that cell, `stairs` = flights by cell, whatever their height.
struct Floors { floor: HashSet<(i32, Cell)>, solid: HashMap<(i32, Cell), Vec<u32>>, stairs: HashMap<Cell, Vec<u32>> }
fn level(y: f32) -> i32 { (y * 100.0).round() as i32 }
/// Cells of one height without a wall between them.
struct Hall { y: f32, cells: Vec<Cell> }

fn part(name: &str) -> Option<&str> { name.strip_prefix("kit/").and_then(|n| n.split_once('/')).map(|(_, p)| p.split('.').next().unwrap_or(p)) }
fn near(a: f32, b: f32, by: f32) -> bool { (a - b).abs() < by }
/// Corners on the map of an object's bounds.
fn footprint(reg: &MeshRegistry, o: &WorldObject) -> (Vec2, Vec2) {
    let a = reg.asset(o.mesh); let (mut lo, mut hi) = (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN));
    for x in [a.min.x, a.max.x] { for z in [a.min.z, a.max.z] { let p = o.pos + o.rot * vec3(x, 0.0, z) * o.scale; lo = lo.min(vec2(p.x, p.z)); hi = hi.max(vec2(p.x, p.z)) } } (lo, hi) }

impl Floors {
    fn read(out: &Out) -> Floors {
        let mut floor: HashSet<(i32, Cell)> = HashSet::new(); let mut over: HashMap<Cell, Vec<f32>> = HashMap::new(); let mut stairs: HashMap<Cell, Vec<u32>> = HashMap::new();
        // what a mesh is, asked once and not for every object
        let kind: Vec<u8> = out.reg.meshes.iter().map(|a| match part(&a.name) { Some("floor" | "floor_stairwell") => 1, Some("stairs") => 3, Some(p) if p.starts_with("roof_flat") || p.starts_with("roof_slope") => 2, _ => 0 }).collect();
        for (i, o) in out.objs.iter().enumerate() { let k = kind.get(o.mesh.0 as usize).copied().unwrap_or(0); if k == 0 { continue } let c = cell(o.pos); if k == 3 { stairs.entry(c).or_default().push(i as u32); continue }
            if !near(o.pos.x, middle(c).x, 0.05) || !near(o.pos.z, middle(c).y, 0.05) { continue } over.entry(c).or_default().push(o.pos.y); if k == 1 { floor.insert((level(o.pos.y), c)); } }
        floor.retain(|(y, c)| over.get(c).is_some_and(|v| v.iter().any(|h| (3.4..4.6).contains(&(h - *y as f32 / 100.0)))));
        let mut storeys: HashMap<Cell, Vec<i32>> = HashMap::new(); for (y, c) in &floor { storeys.entry(*c).or_default().push(*y) } let mut solid: HashMap<(i32, Cell), Vec<u32>> = HashMap::new();
        for (i, o) in out.objs.iter().enumerate().filter(|(_, o)| o.solid) { let m = out.reg.asset(o.mesh); let r = vec2(m.min.x.abs().max(m.max.x.abs()), m.min.z.abs().max(m.max.z.abs())).length() * o.scale + 0.2;
            let c = cell(o.pos); if r < 5.0 && (-1..=1).all(|x| (-1..=1).all(|z| !storeys.contains_key(&(c.0 + x, c.1 + z)))) { continue }
            let (lo, hi) = footprint(out.reg, o); let (a, b) = (cell(vec3(lo.x - 0.2, 0.0, lo.y - 0.2)), cell(vec3(hi.x + 0.2, 0.0, hi.y + 0.2))); let (y0, y1) = (o.pos.y + m.min.y * o.scale, o.pos.y + m.max.y * o.scale);
            for x in a.0..=b.0 { for z in a.1..=b.1 { for y in storeys.get(&(x, z)).into_iter().flatten() { let h = *y as f32 / 100.0; if y0 < h + 2.0 && y1 > h + 0.2 { solid.entry((*y, (x, z))).or_default().push(i as u32) } } } } }
        Floors { floor, solid, stairs } }

    /// Is any collider over the point `p` at one of the heights `at` over the floor?
    fn hit(&self, out: &Out, p: Vec2, y: f32, at: &[f32]) -> bool {
        let Some(v) = self.solid.get(&(level(y), cell(vec3(p.x, 0.0, p.y)))) else { return false };
        v.iter().any(|i| { let o = &out.objs[*i as usize]; let a = out.reg.asset(o.mesh); let q = o.rot.inverse() * (vec3(p.x, y, p.y) - o.pos) / o.scale; at.iter().any(|h| a.shapes.iter().any(|s| touches(s, q + Vec3::Y * (h / o.scale)))) }) }

    /// All halls of [`SMALLEST`] cells or more, from low to high, north to south.
    fn halls(&self, out: &Out) -> Vec<Hall> {
        let mut seen: HashSet<(i32, Cell)> = Default::default(); let mut v = vec![]; let mut all: Vec<(i32, Cell)> = self.floor.iter().copied().collect(); all.sort_by_key(|(y, c)| (*y, c.1, c.0));
        for start in &all { if !seen.insert(*start) { continue } let y = start.0 as f32 / 100.0; let mut cells = vec![]; let mut todo = vec![start.1];
            while let Some(c) = todo.pop() { cells.push(c); for d in SIDES { let n = (c.0 + d.0, c.1 + d.1); if !self.floor.contains(&(start.0, n)) || seen.contains(&(start.0, n)) { continue }
                // open = no wall on more than half of the edge between the two
                let (m, along) = ((middle(c) + middle(n)) * 0.5, vec2(d.1 as f32, d.0 as f32)); let free = (0..6).filter(|i| !self.hit(out, m + along * (*i as f32 * 0.8 - 2.0), y, &[0.6, 1.5])).count(); if free > 3 { seen.insert((start.0, n)); todo.push(n) } } }
            if cells.len() >= SMALLEST { cells.sort_by_key(|c| (c.1, c.0)); v.push(Hall { y, cells }) } } v }
}
/// Is `q` in the shape, or within half a grid step of it? (Walls are thinner than the grid.)
fn touches(s: &Shape, q: Vec3) -> bool { let g = RES * 0.5; match *s { Shape::Box { c, h, rot } => (rot.inverse() * (q - c)).abs().cmple(h + g).all(), Shape::Cyl { c, r, h } => q.y > c.y && q.y < c.y + h && vec2(q.x - c.x, q.z - c.z).length() < r + g, Shape::Sphere { c, r } => q.distance(c) < r + g } }

// ------------------------------------------------------------ the floor of one hall
/// What stands on a hall's floor, on a grid: `block` = colliders, `keep` = in front of doors and stairs. Two walkers must still get everywhere: one as wide as [`WAY`], one as [`SQUEEZE`].
struct Plan { lo: Vec2, n: (i32, i32), y: f32, block: Vec<bool>, keep: Vec<bool>, walk: [Walk; 2] }
/// `tight` = how many things are within `r` of a point of the grid, `ways` = the points that have to stay within reach.
struct Walk { r: f32, tight: Vec<u16>, ways: Vec<usize> }
impl Walk {
    /// The places of `ways` one can walk to from the first of them; `n` is the size of the grid.
    fn reached(&self, n: (i32, i32)) -> Vec<usize> { let Some(&a) = self.ways.first() else { return vec![] }; if self.tight[a] > 0 { return vec![] } let mut seen = vec![false; self.tight.len()]; seen[a] = true; let mut todo = vec![a]; let mut left = self.ways.len() - 1; let mut aim = vec![false; self.tight.len()]; for k in &self.ways { aim[*k] = true }
        while let Some(k) = todo.pop() { if left == 0 { break } let (i, j) = (k as i32 % n.0, k as i32 / n.0); for d in SIDES { let (x, z) = (i + d.0, j + d.1); if x < 0 || z < 0 || x >= n.0 || z >= n.1 { continue } let m = (z * n.0 + x) as usize; if seen[m] || self.tight[m] > 0 { continue } seen[m] = true; if aim[m] { left -= 1 } todo.push(m) } } self.ways.iter().copied().filter(|k| seen[*k]).collect() }
    /// Keep the largest set of places that hang together today; what is cut off already is not this pass's to open.
    fn settle(&mut self, n: (i32, i32)) { let all = std::mem::take(&mut self.ways); let mut left = all.clone(); let mut best = vec![]; while let Some(a) = left.first().copied() { self.ways = std::iter::once(a).chain(all.iter().copied().filter(|k| *k != a)).collect(); let v = self.reached(n); left.retain(|k| *k != a && !v.contains(k)); if v.len() > best.len() { best = v } } self.ways = best }
}
impl Plan {
    fn new(fl: &Floors, out: &Out, h: &Hall, rooms: &[Vec3]) -> Plan {
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN); for c in &h.cells { lo = lo.min(middle(*c) - 2.5); hi = hi.max(middle(*c) + 2.5) } let n = (((hi.x - lo.x) / RES) as i32, ((hi.y - lo.y) / RES) as i32); let size = (n.0 * n.1) as usize;
        let mut p = Plan { lo, n, y: h.y, block: vec![true; size], keep: vec![false; size], walk: [WAY, SQUEEZE].map(|r| Walk { r, tight: vec![0; size], ways: vec![] }) };
        for c in &h.cells { p.each(middle(*c) - 2.5, middle(*c) + 2.5, |p, k, _| p.block[k] = false) }
        // every shape stamps the ground it covers at one of three heights
        let things: BTreeSet<u32> = h.cells.iter().filter_map(|c| fl.solid.get(&(level(h.y), *c))).flatten().copied().collect();
        for i in things { let o = &out.objs[i as usize]; let back = o.rot.inverse(); for s in &out.reg.asset(o.mesh).shapes { let (c, half) = match *s { Shape::Box { c, h, rot } => { let m = Mat3::from_quat(o.rot * rot); (c, m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z) } Shape::Cyl { c, r, h } => (c + Vec3::Y * h * 0.5, vec3(r, h * 0.5, r)), Shape::Sphere { c, r } => (c, Vec3::splat(r)) };
            let (m, half) = (o.pos + o.rot * c * o.scale, half * o.scale + RES * 0.5); if m.y - half.y > h.y + 1.6 || m.y + half.y < h.y + 0.4 { continue }
            let (m, e) = (vec2(m.x, m.z), vec2(half.x, half.z) + 0.01); p.each(m - e, m + e, |p, k, q| if !p.block[k] { let q = back * (vec3(q.x, h.y, q.y) - o.pos) / o.scale; p.block[k] = [0.4, 1.0, 1.6].iter().any(|y| touches(s, q + Vec3::Y * (y / o.scale))) }) } }
        let mut stands = vec![]; let gone: Vec<Vec2> = (0..size).filter(|k| p.block[*k]).map(|k| p.at(k)).collect(); for q in gone { p.mark(q, q, 1) }
        // stairs up from here, and the well of the stairs that come up from below
        for c in &h.cells { for i in fl.stairs.get(c).into_iter().flatten() { let o = &out.objs[*i as usize]; let up = o.rot * Vec3::NEG_Z; let up = vec2(up.x, up.z); let m = vec2(o.pos.x, o.pos.z);
            let foot = if near(o.pos.y, h.y, 0.3) { m - up * 3.4 } else if near(o.pos.y, h.y - 4.0, 0.3) { let side = up.perp().abs(); let (a, b) = (m - up * 2.5 - side * 1.15, m + up * 2.3 + side * 1.15); p.each(a.min(b), a.max(b), |p, k, _| if !p.block[k] { p.block[k] = true; for w in &mut p.walk { w.tight[k] += 1 } }); m + up * 3.4 } else { continue }; stands.push(foot) } }
        for l in out.loot.iter().map(|l| &l.pos).chain(rooms).filter(|l| near(l.y, h.y, 1.0)) { let q = vec2(l.x, l.z); if h.cells.contains(&cell(*l)) { p.each(q - 0.7, q + 0.7, |p, k, _| p.keep[k] = true); stands.push(q) } }
        for q in stands { p.each(q - PORCH, q + PORCH, |p, k, _| p.keep[k] = true); p.way(q) }
        // doors: stretches of an outer edge without a collider, 0.7 m and wider
        for c in &h.cells { for d in SIDES { if h.cells.binary_search_by_key(&(c.1 + d.1, c.0 + d.0), |c| (c.1, c.0)).is_ok() { continue } let (into, along) = (-vec2(d.0 as f32, d.1 as f32), vec2(d.1 as f32, d.0 as f32)); let m = middle(*c) - into * 2.5; let mut from: Option<f32> = None;
            for i in 0..=40 { let u = i as f32 * 0.125 - 2.5; let free = i < 40 && !fl.hit(out, m + along * u, h.y, &[0.4, 1.0, 1.6]); match (free, from) { (true, None) => from = Some(u), (false, Some(a)) => { from = None; if u - a >= 0.5 { let q = m + along * ((a + u) * 0.5); let half = along.abs() * ((u - a) * 0.5 + 0.3); let (x, z) = (q - half, q + half + into * PORCH); p.each(x.min(z).min(q - half + into * PORCH), x.max(z).max(q + half), |p, k, _| p.keep[k] = true); p.way(q + into * 1.15) } } _ => {} } } } }
        p }
    fn at(&self, k: usize) -> Vec2 { self.lo + vec2((k as i32 % self.n.0) as f32 + 0.5, (k as i32 / self.n.0) as f32 + 0.5) * RES }
    fn index(&self, q: Vec2) -> Option<usize> { let g = ((q - self.lo) / RES).floor(); (g.x >= 0.0 && g.y >= 0.0 && g.x < self.n.0 as f32 && g.y < self.n.1 as f32).then(|| (g.y as i32 * self.n.0 + g.x as i32) as usize) }
    /// Every grid point between two corners.
    fn each(&mut self, a: Vec2, b: Vec2, mut f: impl FnMut(&mut Plan, usize, Vec2)) { let g = |v: f32, max: i32| ((v / RES - 0.5).ceil() as i32).clamp(0, max); let (a, b) = (a - self.lo, b - self.lo); for j in g(a.y, self.n.1)..g(b.y, self.n.1) { for i in g(a.x, self.n.0)..g(b.x, self.n.0) { let k = (j * self.n.0 + i) as usize; f(self, k, self.at(k)) } } }
    /// Something stands between `a` and `b` (or no longer, with `by` = -1): nobody walks closer than his half width.
    fn mark(&mut self, a: Vec2, b: Vec2, by: i32) { self.each(a - WAY, b + WAY, |p, k, q| { let d = q.distance(q.clamp(a, b)); for w in &mut p.walk { if d < w.r - 0.01 { w.tight[k] = (w.tight[k] as i32 + by).max(0) as u16 } } }) }
    /// A place that must stay within reach: the nearest point to `q` that is wide enough today.
    fn way(&mut self, q: Vec2) { for n in 0..2 { let mut best: Option<(f32, usize)> = None; for i in -4..=4 { for j in -4..=4 { let p = q + vec2(i as f32, j as f32) * RES; if let Some(k) = self.index(p).filter(|k| self.walk[n].tight[*k] == 0) { let d = p.distance(q); if best.is_none_or(|b| d < b.0) { best = Some((d, k)) } } } } if let Some((_, k)) = best { if !self.walk[n].ways.contains(&k) { self.walk[n].ways.push(k) } } } }
    /// Do both walkers still get to all their places?
    fn open(&self) -> bool { self.walk.iter().all(|w| w.reached(self.n).len() == w.ways.len()) }
    fn settle(&mut self) { let n = self.n; for w in &mut self.walk { w.settle(n) } }
}

// ------------------------------------------------------------ bays
/// Cut a hall into rectangles of at most 4 x 2 or 3 x 3 cells, the largest first. What is smaller than [`SMALLEST`] stays a passage.
fn bays(h: &Hall) -> Vec<(Cell, Cell)> {
    const SIZES: [Cell; 10] = [(3, 3), (4, 2), (2, 4), (3, 2), (2, 3), (4, 1), (1, 4), (2, 2), (3, 1), (1, 3)]; let mut left: BTreeSet<Cell> = h.cells.iter().map(|c| (c.1, c.0)).collect(); let mut v = vec![];
    for (w, d) in SIZES { for (z, x) in left.clone() { let all: Vec<Cell> = (0..d).flat_map(|j| (0..w).map(move |i| (z + j, x + i))).collect(); if all.iter().all(|c| left.contains(c)) { for c in &all { left.remove(c); } v.push(((x, z), (w, d))) } } } v }

/// One thing of a layout: mesh, metres along the bay and across it, the way it faces.
struct Thing { mesh: &'static str, at: Vec2, face: Face }
/// The quay's hand crane under a ceiling: 3.4 m high.
const HOIST: &str = "lantern/hand_crane"; const HOIST_SCALE: f32 = 0.72;
/// Along the bay, against it, away from its first long side, towards it.
#[derive(Clone, Copy)]
enum Face { On, Back, In, Out }
fn thing(mesh: &'static str, u: f32, v: f32, face: Face) -> Thing { Thing { mesh, at: vec2(u, v), face } }
type Group = Vec<Thing>;
/// Steps from `a` to `b`.
fn steps(a: f32, b: f32, by: f32) -> impl Iterator<Item = (usize, f32)> { let n = ((b - a) / by + 1.001).max(0.0) as usize; let spare = if n > 1 { ((b - a) - (n - 1) as f32 * by) * 0.5 } else { (b - a).max(0.0) * 0.5 }; (0..n).map(move |i| (i, a + spare + i as f32 * by)) }

/// The groups of one kind in a bay `l` m long and `w` m wide, most important first.
fn layout(kind: Kind, l: f32, w: f32, turn: usize) -> Vec<Group> {
    use Face::*; let mut g: Vec<Group> = vec![]; let far = w - 0.62; let wide = w > 8.0;
    match kind {
        // benches along the wall, engines on their stands down the middle
        Kind::Workshop => {
            if wide { g.push(vec![thing(HOIST, l * 0.5, w * 0.5 - 0.2, On)]); for (i, u) in steps(3.0, l - 3.0, l - 6.0) { g.push(vec![thing("room/engine_stand", u, w * 0.5, if (i + turn) % 2 == 0 { On } else { Back }), thing("room/workbench", u + 1.9, w * 0.5 - 0.45, Out), thing("room/workbench", u + 1.9, w * 0.5 + 0.45, In)]) } }
            for (i, u) in steps(1.6, l - 1.6, 2.7) { g.push(match (i + turn) % 4 { 0 => vec![thing("room/workbench", u, far, Out)], 1 => vec![thing("clutter/cabinet", u - 0.6, far, Out), thing("clutter/barrel", u + 0.5, far, Out)], 2 => vec![thing("room/engine_stand", u, far - 0.1, Out)], _ => vec![thing("clutter/shelf_store", u, far, Out)] }) }
            for (i, u) in steps(2.0, l - 2.0, 4.2) { g.push(match (i + turn) % 3 { 0 => vec![thing("clutter/crate_stack", u, 0.75, In)], 1 => vec![thing("clutter/crate_wood", u, 0.75, In), thing("clutter/pallet", u + 1.3, 0.75, In)], _ => vec![thing("room/bike_stand", u, 0.55, In), thing("clutter/crate_wood", u + 1.5, 0.75, In)] }) } }
        // racks across the hall, a counter to sort on at the end
        Kind::Sorting => {
            if wide { for (i, u) in steps(2.4, l - 4.2, 3.6) { for (k, v) in steps(3.2, w - 3.2, 2.45) { let m = if (i + k + turn) % 3 == 0 { "room/letter_rack" } else { "clutter/shelf_store" }; g.push(vec![thing(m, u - 0.47, v, Back), thing(if m == "room/letter_rack" { "clutter/shelf_store" } else { "room/letter_rack" }, u + 0.47, v, On)]) } }
                g.push(vec![thing("room/scale_counter", l - 0.7, w * 0.5 - 0.95, Back), thing("clutter/counter", l - 0.7, w * 0.5 + 0.85, Back)]) }
            for (i, u) in steps(1.7, l - 1.7, if wide { 5.4 } else { 2.8 }) { g.push(match (i + turn) % 3 { 0 => vec![thing("room/letter_rack", u, far, Out)], 1 => vec![thing("room/scale_counter", u, far, Out)], _ => vec![thing("clutter/shelf_store", u, far, Out)] }) }
            for (i, u) in steps(2.2, l - 2.2, 4.8) { g.push(if (i + turn) % 2 == 0 { vec![thing("clutter/crate_wood", u, 0.8, In), thing("clutter/hand_trolley", u + 0.95, 0.6, In)] } else { vec![thing("clutter/crate_stack", u, 0.75, In)] }) } }
        // long tables, laid; the kitchen's line at one end
        Kind::Canteen => {
            let row = |v: f32, g: &mut Vec<Group>| for (_, u) in steps(5.0, l - 2.4, 5.1) { for k in [-0.87f32, 0.87] { let mut t = vec![thing("clutter/table", u + k, v, In)]; for s in [-0.4f32, 0.4] { t.push(thing("clutter/chair", u + k + s, v - 0.82, In)); t.push(thing("clutter/chair", u + k + s, v + 0.82, Out)) } g.push(t) } };
            if wide { for (_, v) in steps(2.7, w - 2.7, 4.3) { row(v, &mut g) } } else { row(w * 0.5, &mut g) }
            let line = ["clutter/fridge", "clutter/counter", "clutter/stove", "clutter/counter", "room/sideboard", "clutter/cabinet"]; let mut v = 0.9; for m in line { let half = match m { "clutter/fridge" | "clutter/stove" => 0.42, "clutter/cabinet" => 0.57, _ => 0.86 }; if v + half * 2.0 > w - 0.3 { break } g.push(vec![thing(m, 0.7, v + half, On)]); v += half * 2.0 + 0.02 }
            for (i, u) in steps(3.4, l - 1.6, 5.2) { g.push(vec![thing(["room/sideboard", "room/iron_stove", "clutter/planter"][(i + turn) % 3], u, far, Out)]) } }
        // racks with a walkway down the middle
        Kind::Store => {
            let bay = |u: f32, v: f32, f: Face, k: usize| match k % 4 { 0 => vec![thing("clutter/shelf_store", u, v, f), thing("clutter/shelf_store", u + 2.45, v, f)], 1 => vec![thing("clutter/crate_stack", u, v, f), thing("clutter/barrel", u + 1.6, v, f), thing("clutter/barrel", u + 2.3, v, f)], 2 => vec![thing("room/barrel_rack", u, v, f), thing("clutter/crate_wood", u + 1.8, v, f)], _ => vec![thing("clutter/pallet", u, v, f), thing("clutter/crate_wood", u + 1.3, v, f), thing("clutter/crate_wood", u + 2.4, v, f)] };
            for (i, u) in steps(1.6, l - 4.0, 5.0) { if wide { g.push(bay(u, w * 0.5 - 1.75, Out, i + turn)); g.push(bay(u + 0.4, w * 0.5 + 1.75, In, i + turn + 2)) } g.push(bay(u, far, Out, i * 3 + turn + 1)); if wide { g.push(bay(u, 0.65, In, i * 3 + turn)) } } }
        // a stage at the end, chairs in rows with an aisle
        Kind::Assembly => {
            let n = if w > 12.0 { 3 } else if wide { 2 } else { 1 }; let mut stage = vec![]; for i in 0..n { stage.push(thing(STAGE, 1.6, w * 0.5 + (i as f32 - (n - 1) as f32 * 0.5) * 2.6, On)) } g.push(stage);
            g.push(vec![thing("room/harmonium", 1.2, w - 1.1, On)]); g.push(vec![thing("clutter/cabinet", 0.75, 1.05, On)]);
            for (r, u) in steps(5.2, l - 1.9, 1.75) { for side in [-1.0f32, 1.0] { let room = w * 0.5 - 1.1 - 1.9; let n = ((room / 0.62) as usize).min(6); if n == 0 { continue } g.push(if r > 1 { (0..(room / 1.9) as usize).map(|i| thing("clutter/bench", u, w * 0.5 + side * (2.05 + i as f32 * 1.95), Back)).collect() } else { (0..n).map(|i| thing("clutter/chair", u, w * 0.5 + side * (1.35 + i as f32 * 0.62), Back)).collect() }) } }
            g.push(vec![thing("clutter/bookshelf", l - 0.62, 1.2, Back)]); g.push(vec![thing("room/sideboard", l - 0.62, w - 1.5, Back)]) }
    } g }
/// The planks of the beach's dance floor, 5 m square, small enough to be a stage: 2.6 x 2.6 m, 0.38 m high, so that one can step up.
const STAGE: &str = "clutter/dance_floor"; const STAGE_SCALE: f32 = 0.52; const STAGE_UP: f32 = 0.26;

/// One thing that has its place: mesh, position, yaw, scale and the ground it takes.
struct Set { mesh: &'static str, pos: Vec3, yaw: f32, scale: f32, at: (Vec2, Vec2) }
/// Cover lower than the first is for crouching, up to the second for shooting over, above it for standing.
const BANDS: (f32, f32, f32) = (0.6, 1.15, 1.7);
impl Set { fn height(&self, out: &Out) -> Option<usize> { let h = out.bounds(self.mesh)?.1.y * self.scale; if h < BANDS.0 { None } else if h < BANDS.1 { Some(0) } else if h < BANDS.2 { Some(1) } else { Some(2) } } }
impl Plan {
    fn put(&mut self, at: (Vec2, Vec2), on: bool) { self.each(at.0, at.1, |p, k, _| p.block[k] = on); /* as wide as a collider on the grid */ self.mark(at.0 - RES * 0.5, at.1 + RES * 0.5, if on { 1 } else { -1 }) }
    /// Place `t` where it stands free. `u` and `v` run along and across the bay from its corner `o`.
    fn place(&self, out: &Out, fl: &Floors, t: &Thing, o: Vec2, u: Vec2, v: Vec2) -> Option<Set> {
        let (lo, hi) = out.bounds(t.mesh)?; let (scale, up) = match t.mesh { STAGE => (STAGE_SCALE, STAGE_UP), HOIST => (HOIST_SCALE, 0.0), _ => (1.0, 0.0) }; let d = match t.face { Face::On => u, Face::Back => -u, Face::In => v, Face::Out => -v }; let yaw = (-d.x).atan2(-d.y); let r = Quat::from_rotation_y(yaw);
        // the middle of its bounds stands on the spot, whatever the mesh's own origin is
        let c = r * vec3((lo.x + hi.x) * 0.5, 0.0, (lo.z + hi.z) * 0.5) * scale; let e = (r * vec3(hi.x - lo.x, 0.0, hi.z - lo.z) * 0.5 * scale).abs(); let e = vec2(e.x, e.z); let q = o + u * t.at.x + v * t.at.y; let (a, b) = (q - e, q + e);
        self.index(a)?; self.index(b)?; if self.any(a, b, |k| self.block[k] || self.keep[k]) { return None }
        // nothing tall in front of a window: there the wall is solid at the knee and open at the chest
        if hi.y > 1.25 { let back = q - d * (e.dot(d.abs()) + 0.35); let side = d.perp().abs() * e; for s in [-1.0f32, 0.0, 1.0] { let a = back + side * s; if fl.hit(out, a, self.y, &[0.5]) && !fl.hit(out, a, self.y, &[1.5]) { return None } } }
        Some(Set { mesh: t.mesh, pos: vec3(q.x - c.x, self.y + up, q.y - c.z), yaw, scale, at: (a, b) }) }
    fn any(&self, a: Vec2, b: Vec2, f: impl Fn(usize) -> bool) -> bool { let g = |v: f32, max: i32| ((v / RES - 0.5).ceil() as i32).clamp(0, max); let (a, b) = (a - self.lo, b - self.lo); (g(a.y, self.n.1)..g(b.y, self.n.1)).any(|j| (g(a.x, self.n.0)..g(b.x, self.n.0)).any(|i| f((j * self.n.0 + i) as usize))) }
}
/// Corner, long side, short side, length and width of a bay, one of four ways round.
fn axes(at: (Cell, Cell), turn: usize) -> (Vec2, Vec2, Vec2, f32, f32) {
    let mut o = vec2(at.0.0 as f32, at.0.1 as f32) * 5.0; let size = vec2(at.1.0 as f32, at.1.1 as f32) * 5.0; let (l, w) = (size.max_element(), size.min_element());
    let (mut u, mut v) = if size.x >= size.y { (Vec2::X, Vec2::Y) } else { (Vec2::Y, Vec2::X) }; if turn & 1 == 1 { o += u * l; u = -u } if turn & 2 == 2 { o += v * w; v = -v } (o, u, v, l, w) }
/// Cover to crouch behind, to shoot over and to stand behind: whichever of the three a bay lacks gets one piece along a wall. `all` stands already.
fn cover(out: &Out, fl: &Floors, p: &mut Plan, kind: Kind, at: (Cell, Cell), turn: usize, all: &mut Vec<Set>) {
    let (o, u, v, l, w) = axes(at, turn); let mid: &[&'static str] = if kind == Kind::Workshop { &["room/workbench", "room/engine_stand"] } else { &["room/sideboard", "room/scale_counter", "room/engine_stand"] };
    for (band, with) in [&["clutter/crate_wood", "clutter/barrel"][..], mid, &["clutter/cabinet", "clutter/crate_stack", "clutter/bookshelf"][..]].into_iter().enumerate() {
        if all.iter().any(|s| s.height(out) == Some(band)) { continue }
        'found: for m in with { for (at, face) in [(w - 0.66, Face::Out), (0.66, Face::In)] { for i in 0..((l - 1.6) / 0.4) as usize { let Some(s) = p.place(out, fl, &thing(m, 0.8 + i as f32 * 0.4, at, face), o, u, v) else { continue }; p.put(s.at, true); if p.open() { all.push(s); break 'found } p.put(s.at, false) } } } } }
/// What fits into one bay, `turn` says which way round; the plan is left as it was. The first thing of a group carries it: without the table no chairs. The others are there if they fit,
/// and a group that narrows a way goes. Nothing at all if the heart of the kind finds no room.
fn dress(out: &Out, fl: &Floors, p: &mut Plan, kind: Kind, at: (Cell, Cell), turn: usize) -> Vec<Set> {
    let (o, u, v, l, w) = axes(at, turn);
    // all at once first; only if that closes a way, group by group
    for careful in [false, true] {
        let mut all: Vec<Set> = vec![]; let mut heart = false;
        for (n, g) in layout(kind, l, w, turn / 4).into_iter().enumerate() { let first = all.len(); for (i, t) in g.iter().enumerate() { if let Some(s) = p.place(out, fl, t, o, u, v) { p.put(s.at, true); all.push(s) } else if i == 0 { break } }
            if careful && all.len() > first && !p.open() { for s in all.drain(first..) { p.put(s.at, false) } } heart |= n < kind.heart() && all.len() > first }
        let open = careful || p.open(); for s in &all { p.put(s.at, false) } if open { return if heart { all } else { vec![] } } }
    vec![] }

/// How many things a kind has in an empty bay.
fn whole(kind: Kind, at: (Cell, Cell), turn: usize) -> usize { let (.., l, w) = axes(at, 0); layout(kind, l, w, turn / 4).iter().map(|g| g.len()).sum() }
/// Things that stand only where somebody lives. There a workshop or a store, and only in a hall of more than 100 m2.
const HOME: [&str; 6] = ["clutter/bed", "clutter/sofa", "clutter/stove", "clutter/fridge", "clutter/bathtub", "room/bunk_bed"];

/// How many solid pieces from number `placed` on that are not part of the building stand on every cell of these halls, by cell and floor height in decimetres.
fn pieces(out: &Out, halls: &[Hall], placed: usize) -> HashMap<(Cell, i32), usize> {
    let mut n: HashMap<(Cell, i32), usize> = halls.iter().flat_map(|h| h.cells.iter().map(move |c| ((*c, (h.y * 10.0).round() as i32), 0))).collect(); let ys: HashSet<i32> = n.keys().map(|k| k.1).collect();
    for o in out.objs.iter().skip(placed).filter(|o| o.solid) { let y = (o.pos.y * 10.0).round() as i32; for d in -2..=2 { if !ys.contains(&(y + d)) { continue } if let Some(k) = n.get_mut(&(cell(o.pos), y + d)) { if !out.reg.asset(o.mesh).name.starts_with("kit/") { *k += 1 } } } } n }

/// Dress every big hall that is still bare. `rooms` = the free spot in the middle of every room of the houses of the plan, which stays free; `placed` = the first object that a region's file set. Returns the bays in the order they were set.
pub fn furnish(out: &mut Out, rooms: &[Vec3], placed: usize) -> Vec<Bay> {
    if !HALLS_ON { return vec![] } let city = CITY_ON || std::env::var_os("PAL_CITY_HALLS").is_some(); let fl = Floors::read(out); let mut done: Vec<Bay> = vec![]; let lived: Vec<Vec3> = out.objs.iter().filter(|o| HOME.contains(&out.reg.asset(o.mesh).name.as_str())).map(|o| o.pos).collect();
    let halls = fl.halls(out); let own = pieces(out, &halls, placed);
    for h in halls { let inside = |a: Vec2, b: Vec2| h.cells.iter().any(|c| middle(*c).cmpge(a).all() && middle(*c).cmple(b).all()); if BY_HAND.iter().any(|b| near(b.2, h.y, 1.0) && inside(b.0, b.1)) || !city && inside(CITY.0, CITY.1) { continue }
        let mut p = Plan::new(&fl, out, &h, rooms); p.settle();
        for at in bays(&h) { let lo = vec2(at.0.0 as f32, at.0.1 as f32) * 5.0; let hi = lo + vec2(at.1.0 as f32, at.1.1 as f32) * 5.0; let mut taken = 0; let mut all = 0; p.each(lo + 0.3, hi - 0.3, |p, k, _| { all += 1; taken += p.block[k] as i32 }); let held: usize = (0..at.1.0).flat_map(|x| (0..at.1.1).map(move |z| (x, z))).filter_map(|(x, z)| own.get(&((at.0.0 + x, at.0.1 + z), (h.y * 10.0).round() as i32))).sum();
            if taken as f32 > all as f32 * ENOUGH || held > FEW { continue }
            // a kind none of the neighbours has, next door or a storey up or down; of those the rarest so far
            let turn = (math::hash2(lo.x as i32, lo.y as i32, 166 + h.y as u32) * 4096.0) as usize; let next = |k: Kind| done.iter().filter(|b| b.kind == k && (b.y - h.y).abs() < 9.0 && b.lo.x < hi.x + 6.0 && b.hi.x > lo.x - 6.0 && b.lo.y < hi.y + 6.0 && b.hi.y > lo.y - 6.0).count(); let used = |k: Kind| done.iter().filter(|b| b.kind == k).count();
            let home = lived.iter().any(|q| near(q.y, h.y, 1.0) && q.x > lo.x && q.x < hi.x && q.z > lo.y && q.z < hi.y); if home && h.cells.len() <= 4 { continue }
            let mut kinds: Vec<Kind> = (0..5).map(|i| Kind::ALL[(i + turn) % 5]).filter(|k| !home || matches!(k, Kind::Workshop | Kind::Store)).collect(); kinds.sort_by_key(|k| (next(*k), used(*k)));
            // of the four ways round the first that leaves room for three quarters, or the best
            for kind in kinds { if next(kind) > 0 && !home { break } let mut best: Vec<Set> = vec![]; let mut way = turn; for i in 0..4 { let v = dress(out, &fl, &mut p, kind, at, turn ^ i); if v.len() > best.len() { (best, way) = (v, turn ^ i) } if best.len() * 4 >= whole(kind, at, turn) * 3 { break } }
                if best.len() < LEAST { continue } for s in &best { p.put(s.at, true) } cover(out, &fl, &mut p, kind, at, way, &mut best); let from = out.objs.len(); for s in &best { out.put(s.mesh, s.pos, Quat::from_rotation_y(s.yaw), s.scale, [255; 3]) } done.push(Bay { kind, lo, hi, y: h.y, objs: from..out.objs.len() }); break } } }
    done }

#[cfg(test)]
mod tests { use super::*;
    /// The rules of the pass, asked of the finished island: every kind is used, no two neighbours are alike, nothing stands in anything, whatever is set is indoors, and one can
    /// still walk 1.6 m wide between the same doors as before.
    #[test] fn big_halls_are_furnished() {
        let reg = crate::proxy::dev_registry(); let g = crate::generate_full(crate::ISLAND_SEED, &reg); let v = &g.halls; assert!(v.len() >= 20, "{}", v.len()); for k in Kind::ALL { assert!(v.iter().any(|b| b.kind == k), "{k:?} is missing") }
        let inside: HashSet<u32> = crate::indoor_objects(&g.world, &reg).into_iter().collect(); let mut bare = Out::new(&reg); let set: HashSet<usize> = v.iter().flat_map(|b| b.objs.clone()).collect(); bare.objs = g.world.objects.iter().enumerate().filter(|(i, _)| !set.contains(i)).map(|(_, o)| *o).collect(); bare.loot = g.world.loot.clone(); let mut full = Out::new(&reg); full.objs = g.world.objects.clone(); full.loot = g.world.loot.clone();
        for (i, b) in v.iter().enumerate() {
            assert!(b.objs.len() >= LEAST, "{i}: {} things", b.objs.len()); for j in b.objs.clone() { let o = &g.world.objects[j]; let (lo, hi) = footprint(&reg, o); assert!(inside.contains(&(j as u32)), "{i}: {} can be seen from the street", reg.asset(o.mesh).name); assert!(lo.cmpge(b.lo).all() && hi.cmple(b.hi).all(), "{i}: {} left its bay", reg.asset(o.mesh).name) }
            for a in &v[..i] { let wall = (a.y - b.y).abs() < 1.0 && a.lo.x < b.hi.x + 1.0 && a.hi.x > b.lo.x - 1.0 && a.lo.y < b.hi.y + 1.0 && a.hi.y > b.lo.y - 1.0; assert!(!wall || a.kind != b.kind || a.kind == Kind::Workshop || a.kind == Kind::Store, "{:?} next to {:?} at {}", a.kind, b.kind, b.lo) } }
        let (f0, f1) = (Floors::read(&bare), Floors::read(&full)); for h in f0.halls(&bare) { if !v.iter().any(|b| near(b.y, h.y, 0.1) && h.cells.contains(&cell(vec3(b.lo.x + 1.0, 0.0, b.lo.y + 1.0)))) { continue } let mut p = Plan::new(&f0, &bare, &h, &[]); p.settle(); let mut q = Plan::new(&f1, &full, &h, &[]); for i in 0..2 { q.walk[i].ways = p.walk[i].ways.clone() } assert!(q.open(), "a way is closed at {:?} y {}", middle(h.cells[0]), h.y) } }
    #[test] fn bays_cover_a_hall_once() { let h = Hall { y: 0.0, cells: (0..5).flat_map(|z| (0..7).map(move |x| (x, z))).filter(|c| *c != (3, 2)).collect() }; let mut seen = HashSet::new(); for (a, n) in bays(&h) { assert!(n.0 * n.1 >= SMALLEST as i32); for x in 0..n.0 { for z in 0..n.1 { assert!(h.cells.contains(&(a.0 + x, a.1 + z)) && seen.insert((a.0 + x, a.1 + z))) } } } assert!(seen.len() >= 28, "{}", seen.len()) }
}
