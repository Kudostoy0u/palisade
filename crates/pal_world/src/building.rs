//! Building assembler: footprint in 5 m modules -> kit parts, rooms, furniture and loot.
//!
//! Stages: party pre-pass over all buildings (shared walls, corner posts, roof rims) -> per building, in parallel: staircase lane, entrances, facade,
//! rooms and partitions, shell parts, furniture (every solid piece is accepted only if all exits of its room stay connected), loot -> ordered emission.
//! Everything inside `Asm` uses facade space: x along the front, z into the depth, front wall at z = 0. Side q = 0 front, 1 = -X, 2 back, 3 = +X.
use crate::out::Out;
use pal_core::math::Rng;
use pal_core::*;
use rayon::prelude::*;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
#[path = "rooms.rs"]
pub mod rooms;

/// Expected chests per floor cell (5x5 m, all storeys).
pub const CHESTS_PER_CELL: f32 = 0.075;
/// Expected loose floor items per floor cell.
pub const FLOOR_LOOT_PER_CELL: f32 = 0.27;
/// Expected ammo boxes per floor cell.
pub const AMMO_PER_CELL: f32 = 0.055;
/// Chance of a chest on a roof that can be reached by stairs.
pub const ROOF_CHEST: f32 = 0.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Roof { /// pitched, ridge along the facade; depth must be even (each 2 modules = one ridge). Falls back to a front gable (even width) or flat roof when the depth is odd or an eave would cut into a neighbour.
    Gable, /// parapet + walkable, reached by stairs when `roof_access`
    Flat, /// single pitch over depth 1, high false front
    Shed }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Use { House, Shop, Office, Warehouse, Barn, Cabin, Lab, Garage, Inn, Ruin }
/// `gx, gz` = world grid index (metres / 5) of the footprint's minimum corner in WORLD axes. `w` = modules along the facade, `d` = depth.
#[derive(Clone, Copy, Debug)]
pub struct Bld { pub style: &'static str, pub gx: i32, pub gz: i32, pub w: i32, pub d: i32, /// 0 N, 1 W, 2 S, 3 E
    pub face: u8, /// floor height (multiple of 4 on the build grid)
    pub y: f32, pub storeys: i32, pub roof: Roof, pub usage: Use, pub tint: [u8; 3], pub accent: [u8; 3], /// no intermediate floors except `loft` rows at the back
    pub hall: bool, pub loft: i32, pub porch: bool, pub roof_access: bool, pub seed: u64,
    /// multiplies the kit's roof colour; white = the style's own roof with a slight seeded variation
    pub roof_tint: [u8; 3], /// ridge runs front to back (needs even `w`)
    pub front_gable: bool, /// different kit style from the first floor up (brick base with siding above, ...)
    pub upper: Option<&'static str>, /// loot multiplier for this building
    pub loot: f32, /// paint finish 0..3 of the kit, cabins also 4 (dusk blue, only on request); 255 = chosen so that no neighbour of the same style repeats it
    pub finish: u8, /// no automatic furniture and no automatic loot: the rooms are furnished by hand (`Y::Floor`)
    pub bare: bool, /// wallpaper, tiles and panelling on the room side of every wall (suburb, brick, modern)
    pub lined: bool, /// stands on piles over water or a slope: no pad under it, no yard and no worn ground around it; the region builds piles and the way in
    pub piles: bool, /// slopes and ridge of another kit (`thatch`) on this building's walls; gables and porch stay with the walls
    pub roof_style: Option<&'static str> }
impl Bld {
    pub fn new(style: &'static str, usage: Use, w: i32, d: i32, storeys: i32, roof: Roof) -> Self { Bld { style, gx: 0, gz: 0, w, d, face: 0, y: f32::NAN, storeys, roof, usage, tint: [255; 3], accent: [255; 3], hall: false, loft: 0, porch: false, roof_access: false, seed: 0, roof_tint: [255; 3], front_gable: false, upper: None, loot: 1.0, finish: 255, bare: false, lined: false, piles: false, roof_style: None } }
    pub fn tint(mut self, t: u32) -> Self { self.tint = mesh::rgb(t); self }
    pub fn accent(mut self, t: u32) -> Self { self.accent = mesh::rgb(t); self }
    pub fn hall(mut self, loft: i32) -> Self { self.hall = true; self.loft = loft; self }
    pub fn porch(mut self) -> Self { self.porch = true; self }
    pub fn roof_access(mut self) -> Self { self.roof_access = true; self }
    pub fn at_y(mut self, y: f32) -> Self { self.y = y; self }
    pub fn roof_tint(mut self, t: u32) -> Self { self.roof_tint = mesh::rgb(t); self }
    pub fn front_gable(mut self) -> Self { self.front_gable = true; self }
    pub fn upper(mut self, style: &'static str) -> Self { self.upper = Some(style); self }
    pub fn loot(mut self, k: f32) -> Self { self.loot = k; self }
    pub fn bare(mut self) -> Self { self.bare = true; self.loot = 0.0; self }
    pub fn finish(mut self, f: u8) -> Self { self.finish = f; self }
    pub fn lined(mut self) -> Self { self.lined = true; self }
    pub fn piles(mut self) -> Self { self.piles = true; self }
    pub fn roof_style(mut self, style: &'static str) -> Self { self.roof_style = Some(style); self }
    /// World-space footprint (min, max).
    pub fn rect(&self) -> (Vec2, Vec2) { let (a, b) = if self.face % 2 == 0 { (self.w, self.d) } else { (self.d, self.w) }; let lo = vec2(self.gx as f32, self.gz as f32) * 5.0; (lo, lo + vec2(a as f32, b as f32) * 5.0) }
    /// Local facade space (x along the front, z into the depth, front at z = 0 looking -Z) to world.
    pub fn to_world(&self, x: f32, y: f32, z: f32) -> Vec3 { let (lo, hi) = self.rect(); let c = (lo + hi) * 0.5; let q = Quat::from_rotation_y(self.yaw()) * vec3(x - self.w as f32 * 2.5, 0.0, z - self.d as f32 * 2.5); vec3(c.x + q.x, self.y + y, c.y + q.z) }
    pub fn yaw(&self) -> f32 { self.face as f32 * FRAC_PI_2 }
    fn lvl(&self) -> i32 { (self.y / 4.0).round() as i32 }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Room { Living, Kitchen, Bed, Bath, Hall, Shop, Storage, Office, Work, Lab, Lounge, Barn, Depot, Cabin, Ruin, Roof }
/// What the assembler decided, in world space: for tests, bots and debugging.
#[derive(Clone, Debug)]
pub struct RoomInfo { pub storey: i32, pub kind: Room, /// min/max of each 5 m cell of the room
    pub cells: Vec<(Vec2, Vec2)>, /// free, reachable floor position near the middle
    pub anchor: Vec3 }
#[derive(Clone, Copy, Debug)]
pub struct DoorInfo { /// floor level, middle of the opening
    pub pos: Vec3, /// faces out of the building (or out of the room)
    pub yaw: f32, pub half: f32, pub exterior: bool, /// hinge edge of a `door_panel`; closed leaf = this position with yaw `yaw`, open = `yaw - 1.9` (swings inward)
    pub hinge: Vec3, pub style: &'static str, pub finish: u8, /// index into Out::objs of the leaf standing ajar (visual only, not solid), if one was placed
    pub leaf: Option<usize> }
#[derive(Clone, Debug, Default)]
pub struct BldInfo { /// the household or trade of `rooms.rs`
    pub tenant: &'static str, pub rooms: Vec<RoomInfo>, pub doors: Vec<DoorInfo>, /// index ranges into Out::objs / Out::loot
    pub objs: std::ops::Range<usize>, pub loot: std::ops::Range<usize>, /// (index into Out::objs, index into rooms)
    pub furniture: Vec<(usize, usize)>, /// highest storey players can walk to (== storeys when the roof is accessible)
    pub top: i32, /// ground taken outside the footprint by stairs, bays and lean-tos (centre, radius)
    pub annex: Vec<(Vec2, f32)> }

/// Emits all buildings (kit parts, furniture as objects; loot into `out.loot`).
pub fn assemble(blds: &[Bld], out: &mut Out) { assemble_info(blds, out); }
pub fn assemble_info(blds: &[Bld], out: &mut Out) -> Vec<BldInfo> {
    let dims = Dims::new(out); let party = Party::new(blds);
    let built: Vec<Asm> = blds.par_iter().enumerate().map(|(i, b)| { let mut a = Asm::new(i, b, &dims, &party); a.run(); a }).collect();
    built.into_iter().map(|a| a.emit(out)).collect()
}

const WHITE: [u8; 3] = [255; 3];
/// Half width of the walkable margin kept around everything solid (capsule radius 0.36 plus slack).
const CLEAR: f32 = 0.42;
/// Side length of the occupancy grid used to keep rooms walkable.
const RES: f32 = 0.25;
/// Whole wall panels of a ruin: side, place along it and storey, with the number of the part and whether it is the door.
type Whole = std::collections::BTreeMap<(u8, i32, i32), (usize, bool)>;
const DV: [(i32, i32); 4] = [(0, -1), (-1, 0), (0, 1), (1, 0)];
/// Outward normal of side q (x, z).
fn nv(q: u8) -> Vec2 { let d = DV[q as usize & 3]; vec2(d.0 as f32, d.1 as f32) }
/// Local +X of a part placed with yaw q * 90 deg.
fn tv(q: u8) -> Vec2 { [vec2(1., 0.), vec2(0., -1.), vec2(-1., 0.), vec2(0., 1.)][q as usize & 3] }

/// Furniture bounds from the registry, or on-spec fallbacks.
struct Dims(HashMap<String, (Vec3, Vec3)>);
const PIECES: &[(&str, f32, f32, f32)] = &[("clutter/sofa", 2.1, 0.9, 0.95), ("clutter/armchair", 1.0, 0.95, 0.95), ("clutter/bed", 1.7, 1.1, 2.15), ("clutter/table", 1.7, 0.76, 0.95), ("clutter/chair", 0.5, 0.95, 0.5), ("clutter/fridge", 0.8, 1.8, 0.75), ("clutter/stove", 0.78, 0.92, 0.7), ("clutter/counter", 1.6, 0.92, 0.65), ("clutter/cabinet", 1.1, 1.9, 0.5), ("clutter/bookshelf", 1.1, 2.1, 0.4), ("clutter/tv_stand", 1.6, 1.26, 0.5), ("clutter/toilet", 0.45, 0.8, 0.7), ("clutter/sink", 0.7, 0.9, 0.5), ("clutter/bathtub", 1.75, 0.6, 0.8), ("clutter/floor_lamp", 0.42, 1.7, 0.42), ("clutter/rug", 2.6, 0.02, 1.8), ("clutter/desk", 1.5, 0.78, 0.75), ("clutter/shelf_store", 2.4, 1.8, 0.9),
    ("clutter/crate_wood", 1.0, 1.0, 1.0), ("clutter/crate_stack", 2.1, 2.0, 1.1), ("clutter/pallet", 1.2, 0.15, 1.0), ("clutter/barrel", 0.6, 0.9, 0.6), ("clutter/hay_bale", 1.2, 0.6, 0.6), ("clutter/hay_round", 1.3, 1.4, 1.4), ("clutter/tractor", 2.2, 2.6, 4.0), ("clutter/car_sedan", 1.9, 1.5, 4.5), ("clutter/car_pickup", 2.0, 1.9, 5.3), ("clutter/shipping_container", 2.44, 2.6, 6.06), ("clutter/fence_wood", 5.0, 1.2, 0.15), ("clutter/planter", 1.4, 0.7, 0.6), ("clutter/solar_panel", 2.2, 1.6, 1.8), ("clutter/antenna_dish", 2.4, 3.2, 1.0), ("clutter/bench", 1.8, 0.93, 0.6), ("clutter/trash_can", 0.6, 1.0, 0.6), ("nature/rock_s_a", 1.2, 0.8, 1.1), ("nature/rock_s_b", 1.0, 0.7, 1.3), ("gear/chest_closed", 1.1, 0.75, 0.7), ("gear/ammo_box", 0.5, 0.35, 0.35)];
impl Dims {
    fn new(out: &Out) -> Self { Dims(PIECES.iter().chain(rooms::PIECES).map(|p| (p.0.to_string(), out.bounds(p.0).unwrap_or((vec3(-p.1 * 0.5, 0.0, -p.3 * 0.5), vec3(p.1 * 0.5, p.2, p.3 * 0.5))))).chain(KIT_DIMS.iter().flat_map(|n| STYLES.iter().filter_map(move |s| { let full = format!("kit/{s}/{n}"); out.bounds(&full).map(|b| (full, b)) }))).collect()) }
    fn of(&self, n: &str) -> (Vec3, Vec3) { self.0.get(n).copied().unwrap_or((vec3(-0.5, 0.0, -0.5), vec3(0.5, 1.0, 0.5))) }
}
const STYLES: [&str; 6] = ["suburb", "brick", "barn", "modern", "industrial", "cabin"];
const KIT_DIMS: [&str; 25] = ["wall_drapes", "wall_ruin_a", "wall_ruin_b", "ruin_heap", "corner_l", "pilaster", "awning", "sign_blank", "chimney", "porch", "wall_bay", "stairs_ext", "landing", "balcony", "leanto", "dormer", "downpipe", "hood", "awning_small", "cooler", "vent_wall", "vent_roof", "aerial", "ceiling_light", "door_panel"];
/// (half width, sill) of wall_window / wall_window2 openings per style.
fn windows(style: &str) -> [(f32, f32); 2] { match style { "brick" => [(0.8, 0.8), (1.8, 0.7)], "barn" => [(0.75, 1.15), (1.8, 1.15)], "modern" => [(1.75, 0.7), (2.15, 0.7)], "industrial" => [(1.85, 1.75), (2.05, 1.05)], "cabin" => [(0.75, 1.0), (1.75, 1.0)], _ => [(0.85, 0.9), (1.75, 0.9)] } }

// ---------------------------------------------------------------- shared edges
/// (0 = edge along X | 1 = along Z, grid x, grid z, storey level in world units of 4 m)
type Key = (u8, i32, i32, i32);
#[derive(Default)]
struct Party { wall: HashMap<Key, Vec<u32>>, rim: HashMap<Key, Vec<u32>>, post: HashMap<(i32, i32, i32), u32>, roofs: Vec<(Roof, bool)>, look: Vec<(u8, [u8; 3])>, rects: Vec<(Vec2, Vec2)>, /// false fronts of shed roofs
    front: HashMap<Key, u32> }
fn side_len(b: &Bld, q: u8) -> i32 { if q % 2 == 0 { b.w } else { b.d } }
/// Middle of panel i of side q, facade space.
fn panel(b: &Bld, q: u8, i: i32) -> Vec2 { let t = i as f32 * 5.0 + 2.5; match q { 0 => vec2(t, 0.0), 1 => vec2(0.0, t), 2 => vec2(t, b.d as f32 * 5.0), _ => vec2(b.w as f32 * 5.0, t) } }
fn edge_key(b: &Bld, q: u8, i: i32, lvl: i32) -> Key { let p = panel(b, q, i); let w = b.to_world(p.x, 0.0, p.y); if (q + b.face) % 2 == 0 { (0, (w.x / 5.0).floor() as i32, (w.z / 5.0).round() as i32, lvl) } else { (1, (w.x / 5.0).round() as i32, (w.z / 5.0).floor() as i32, lvl) } }
fn vert_key(b: &Bld, x: i32, z: i32, lvl: i32) -> (i32, i32, i32) { let w = b.to_world(x as f32 * 5.0, 0.0, z as f32 * 5.0); ((w.x / 5.0).round() as i32, (w.z / 5.0).round() as i32, lvl) }
impl Party {
    fn new(blds: &[Bld]) -> Self {
        let mut p = Party::default();
        for (n, b) in blds.iter().enumerate() { if b.usage == Use::Ruin { continue } let l0 = b.lvl();
            for q in 0..4 { for i in 0..side_len(b, q) { for s in 0..b.storeys { p.wall.entry(edge_key(b, q, i, l0 + s)).or_default().push(n as u32) } p.rim.entry(edge_key(b, q, i, l0 + b.storeys)).or_default().push(n as u32) } }
            for (x, z) in [(0, 0), (b.w, 0), (0, b.d), (b.w, b.d)] { for s in 0..b.storeys { p.post.entry(vert_key(b, x, z, l0 + s)).or_insert(n as u32); } } }
        // a pitched roof needs an even span and free eaves
        for (n, b) in blds.iter().enumerate() { let touch = |q: u8| (0..side_len(b, q)).any(|i| [b.storeys - 1, b.storeys].iter().any(|s| p.other_wall(n, edge_key(b, q, i, b.lvl() + s)).is_some()));
            let along = b.d % 2 == 0 && !touch(0) && !touch(2); let across = b.w % 2 == 0 && !touch(1) && !touch(3);
            p.roofs.push(match b.roof { Roof::Gable => if b.front_gable && across { (Roof::Gable, true) } else if along { (Roof::Gable, false) } else if across { (Roof::Gable, true) } else { (Roof::Flat, false) }, Roof::Shed if b.d != 1 || touch(2) => (Roof::Flat, false), r => (r, false) }) }
        for b in blds { p.rects.push(b.rect()); let l = look(blds, &p.look, b); p.look.push(l) }
        for (n, b) in blds.iter().enumerate() { if p.roofs[n].0 == Roof::Shed && b.usage != Use::Ruin { for i in 0..b.w { p.front.insert(edge_key(b, 0, i, b.lvl() + b.storeys), n as u32); } } }
        p }
    fn other_wall(&self, n: usize, k: Key) -> Option<u32> { self.wall.get(&k).and_then(|v| v.iter().copied().find(|o| *o != n as u32)) }
    fn other_rim(&self, n: usize, k: Key) -> Option<u32> { self.rim.get(&k).and_then(|v| v.iter().copied().find(|o| *o != n as u32)) }
}

/// Wall colour of every finish, to read an authored strong tint as a wish for a finish.
fn finishes(style: &str) -> [[u8; 3]; 4] { match style { "suburb" => [[250, 238, 210], [138, 174, 200], [246, 190, 154], [178, 214, 186]], "brick" => [[196, 106, 84], [252, 250, 243], [230, 180, 104], [162, 198, 192]], "barn" => [[168, 68, 56], [224, 178, 98], [196, 190, 178], [124, 152, 120]], "modern" => [[244, 238, 224], [224, 166, 134], [104, 122, 152], [194, 206, 184]], "industrial" => [[92, 150, 150], [230, 182, 84], [238, 228, 204], [150, 104, 128]], _ => [[206, 150, 90], [128, 88, 62], [126, 138, 96], [184, 176, 160]] } }
/// Finish and remaining tint of a building: authored finish, else the finish nearest to a strong tint, else the one least used among neighbours of the same style.
fn look(all: &[Bld], done: &[(u8, [u8; 3])], b: &Bld) -> (u8, [u8; 3]) { let v = |c: [u8; 3]| vec3(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0; let t = v(b.tint); let strong = t.max_element() - t.min_element() > 0.16; let near = |c: Vec3| { let d = c - t; d.dot(d) };
    let main = if b.style == "suburb" || b.upper == Some("suburb") { "suburb" } else { b.style }; if b.finish < 4 || (b.finish == 4 && b.style == "cabin") { return (b.finish, if strong { WHITE } else { b.tint }) } let c = finishes(main); if strong { let k = (0..4).min_by(|x, y| near(v(c[*x])).total_cmp(&near(v(c[*y])))).unwrap_or(0); return (k as u8, WHITE) }
    let (lo, hi) = b.rect(); let m = (lo + hi) * 0.5; let mut use_ = [0.0f32; 4]; for (o, l) in all.iter().zip(done) { if o.style != b.style || l.0 > 3 { continue } let (lo, hi) = o.rect(); let d = m.distance((lo + hi) * 0.5); if d < 70.0 { use_[l.0 as usize & 3] += 1.0 / (d * d).max(1.0) } } let k0 = (b.seed >> 7) as usize; let k = (0..4).map(|k| (k + k0) % 4).min_by(|x, y| use_[*x].total_cmp(&use_[*y])).unwrap_or(0); (k as u8, b.tint) }

/// Lining for a kind of room, as `pal_props::kit` names them; sheds, cabins and ruins show their own boards.
fn finish_of(k: Room) -> Option<&'static str> { use Room::*; Some(match k { Bed => "bed", Office | Lab => "study", Living | Lounge => "living", Kitchen | Shop | Bath => "kitchen", Hall => "hall", Work | Storage | Depot => "store", Barn | Cabin | Ruin | Roof => return None }) }
/// Copy of `pal_props::kit::tint_for`, because this crate knows the props by name only; a test under the feature `props` compares the two.
fn lining_tint(m: &str, seed: u32) -> [u8; 3] { let t: &[[u8; 3]] = match m { "bed" => &[[210, 217, 182], [232, 202, 192], [198, 212, 226]], "study" => &[[150, 184, 158], [168, 196, 150]], "living" => &[[232, 204, 150], [236, 190, 172]], "kitchen" => &[[250, 240, 214], [238, 236, 220]], "hall" => &[[176, 200, 206], [214, 196, 166], [196, 206, 180]], _ => &[[250, 244, 230], [226, 206, 178]] };
    t[match m { "bed" => seed as usize % t.len(), "living" => usize::from((seed / 3) % 3 == 2), _ => (seed / 3) as usize % t.len() }] }

// ---------------------------------------------------------------- per-building state
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum E { Open, Wall, /// party wall shared with a neighbouring building
    Party, Win, Win2, Door, Wide, /// no floor on the other side
    Void }
fn wallish(e: E) -> bool { !matches!(e, E::Open | E::Void) }
#[derive(Clone, Copy, Debug)]
struct R { lo: Vec2, hi: Vec2 }
impl R {
    fn new(a: Vec2, b: Vec2) -> R { R { lo: a.min(b), hi: a.max(b) } }
    fn grow(self, g: f32) -> R { R { lo: self.lo - g, hi: self.hi + g } }
    fn hits(&self, o: &R) -> bool { self.lo.x < o.hi.x && o.lo.x < self.hi.x && self.lo.y < o.hi.y && o.lo.y < self.hi.y }
    fn has(&self, p: Vec2) -> bool { p.cmpge(self.lo).all() && p.cmple(self.hi).all() }
    fn mid(&self) -> Vec2 { (self.lo + self.hi) * 0.5 }
}
/// Staircase: first stair cell, its direction of ascent (as a side index), number of flights, and the side on which every second flight
/// climbs back. The railed stairwell floor blocks the foot of a stair in the same cell, so flights never stack directly.
#[derive(Clone, Copy, Debug)]
struct Lane { x: i32, z: i32, dir: u8, flights: i32, side: u8 }
/// One flight: stair cell and direction of ascent.
#[derive(Clone, Copy, Debug)]
struct Flight { x: i32, z: i32, dir: u8 }
impl Flight {
    fn cell(&self) -> (i32, i32) { (self.x, self.z) }
    fn foot(&self) -> (i32, i32) { let v = DV[self.dir as usize]; (self.x - v.0, self.z - v.1) }
    fn head(&self) -> (i32, i32) { let v = DV[self.dir as usize]; (self.x + v.0, self.z + v.1) }
}
impl Lane { /// flight that starts on storey s
    fn flight(&self, s: i32) -> Flight { let v = DV[self.side as usize & 3]; if s % 2 == 0 { Flight { x: self.x, z: self.z, dir: self.dir } } else { Flight { x: self.x + v.0, z: self.z + v.1, dir: (self.dir + 2) % 4 } } } }
struct Rm { kind: Room, cells: Vec<(i32, i32)>, /// points that must stay connected
    must: Vec<Vec2>, anchor: Vec2 }
/// One walkable level.
struct Fl { s: i32, room: Vec<i16>, edge: Vec<[E; 4]>, keep: Vec<R>, rooms: Vec<Rm>, grid: Vec<u16> }
struct Item { name: &'static str, fl: usize, room: usize, p: Vec2, y: f32, yaw: f32, tint: [u8; 3], r: R, solid: bool, loot: Option<LootKind> }
struct Part { name: String, p: Vec3, yaw: f32, tint: [u8; 3], door: bool }
#[derive(Clone, Copy)]
struct Opt { y: f32, gap: f32, tint: [u8; 3], solid: bool, loot: Option<LootKind> }
const O: Opt = Opt { y: 0.0, gap: 0.03, tint: WHITE, solid: true, loot: None };
/// Candidate position along a wall: cell, side, offset along the wall, distance to the nearest end of the run, in front of a window.
#[derive(Clone, Copy)]
struct Ws { c: (i32, i32), q: u8, t: f32, end: f32, win: bool }

struct Asm<'a> { n: usize, b: &'a Bld, w: i32, d: i32, dims: &'a Dims, party: &'a Party, rng: Rng, roof: Roof, across: bool, open: bool, accent: [u8; 3], roof_tint: [u8; 3], cloth: [[u8; 3]; 3],
    /// facade per storey and side
    ext: Vec<[Vec<E>; 4]>, lane: Option<Lane>, fl: Vec<Fl>, parts: Vec<Part>, items: Vec<Item>, floor_loot: Vec<(usize, Vec2)>, front: i32,
    finish: u8, tint: [u8; 3], bay: Option<i32>, /// exterior stairs: side, panel of the flight, panel of the landing
    outer: Option<(u8, i32, i32)>, balcony: Option<(u8, i32)>, annex: Vec<(Vec2, f32)> }

impl<'a> Asm<'a> {
    fn new(n: usize, b: &'a Bld, dims: &'a Dims, party: &'a Party) -> Self {
        let mut rng = Rng::new(b.seed ^ 0x5A17); let (roof, across) = party.roofs[n];
        const CLOTH: [[u8; 3]; 8] = [[43, 154, 152], [224, 168, 58], [178, 82, 68], [127, 163, 189], [232, 166, 132], [112, 108, 142], [146, 172, 118], [226, 208, 172]];
        const ACC: [[u8; 3]; 5] = [[43, 154, 152], [238, 99, 69], [217, 153, 58], [61, 79, 115], [146, 84, 104]];
        let c0 = rng.below(8); let c1 = (c0 + 1 + rng.below(6)) % 8; let c2 = (c1 + 1 + rng.below(6)) % 8; let k = 226 + rng.below(30) as u8; let k2 = 226 + rng.below(30) as u8;
        let accent = if b.accent == WHITE { ACC[rng.below(5)] } else { b.accent }; let roof_tint = if b.roof_tint == WHITE { [k, (k / 2 + k2 / 2), k2] } else { b.roof_tint };
        Asm { n, b, w: b.w.max(1), d: b.d.max(1), dims, party, rng, roof, across, open: b.hall || matches!(b.usage, Use::Barn | Use::Warehouse | Use::Garage), accent, roof_tint, cloth: [CLOTH[c0], CLOTH[c1], CLOTH[c2]], ext: vec![], lane: None, fl: vec![], parts: vec![], items: vec![], floor_loot: vec![], front: 0, finish: party.look[n].0, tint: party.look[n].1, bay: None, outer: None, balcony: None, annex: vec![] } }
    fn at(&self, x: i32, z: i32) -> usize { (z * self.w + x) as usize }
    fn inside(&self, x: i32, z: i32) -> bool { x >= 0 && z >= 0 && x < self.w && z < self.d }
    fn top(&self) -> i32 { self.lane.map_or(0, |l| l.flights) }
    fn style(&self, s: i32) -> &'static str { if s > 0 { self.b.upper.unwrap_or(self.b.style) } else { self.b.style } }
    fn part(&mut self, s: i32, part: &str, p: Vec3, q: u8, tint: [u8; 3]) { let name = format!("kit/{}/{part}", self.style(s)); self.parts.push(Part { name, p, yaw: (q & 3) as f32 * FRAC_PI_2, tint, door: false }) }
    /// One slope or ridge. A roof of another kit has its own end pieces: `_l` is open on the part's own -X side, `_r` on +X. `at` of `run` cells along the ridge.
    fn cover(&mut self, s: i32, part: &str, p: Vec3, q: u8, at: i32, run: i32, tint: [u8; 3]) {
        let Some(st) = self.b.roof_style else { return self.part(s, part, p, q, tint) }; let end = if run < 2 { "" } else if at == 0 { if q % 4 == 0 || q % 4 == 3 { "_l" } else { "_r" } } else if at == run - 1 { if q % 4 == 0 || q % 4 == 3 { "_r" } else { "_l" } } else { "" };
        let part = match (part, end) { ("roof_slope", "_l") => "gable_end_l", ("roof_slope", "_r") => "gable_end_r", ("roof_ridge", "_l") => "ridge_end_l", ("roof_ridge", "_r") => "ridge_end_r", (o, _) => o };
        self.parts.push(Part { name: format!("kit/{st}/{part}"), p, yaw: (q & 3) as f32 * FRAC_PI_2, tint: WHITE, door: false }) }
    /// Part attached to wall panel i of side q.
    fn on(&mut self, s: i32, part: &str, q: u8, i: i32, tint: [u8; 3]) { let p = panel(self.b, q, i); self.part(s, part, vec3(p.x, s as f32 * 4.0, p.y), q, tint) }
    fn has(&self, s: i32, part: &str) -> bool { self.dims.0.contains_key(format!("kit/{}/{part}", self.style(s)).as_str()) }
    /// Nothing built within `depth` metres outside the panel.
    fn free(&self, q: u8, i: i32, depth: f32) -> bool { let p = panel(self.b, q, i); let (a, c) = (p + tv(q) * 4.4 + nv(q) * 0.3, p - tv(q) * 4.4 + nv(q) * depth); /* room beside it too: a neighbour's door may stand in the inner corner */ let (a, c) = (self.b.to_world(a.x, 0., a.y), self.b.to_world(c.x, 0., c.y)); let (lo, hi) = (vec2(a.x.min(c.x), a.z.min(c.z)), vec2(a.x.max(c.x), a.z.max(c.z))); !self.party.rects.iter().enumerate().any(|(n, r)| n != self.n && lo.x < r.1.x && r.0.x < hi.x && lo.y < r.1.y && r.0.y < hi.y) }
    fn take(&mut self, q: u8, i: i32, out: f32, r: f32) { let p = panel(self.b, q, i) + nv(q) * out; let w = self.b.to_world(p.x, 0., p.y); self.annex.push((vec2(w.x, w.z), r)) }
    fn cell_mid(&self, x: i32, z: i32) -> Vec2 { vec2(x as f32, z as f32) * 5.0 + 2.5 }
    fn neighbour(&self, q: u8, i: i32, s: i32) -> bool { self.party.other_wall(self.n, edge_key(self.b, q, i, self.b.lvl() + s)).is_some() }
    /// Flight leaving storey s upwards / flight arriving on storey s through its floor.
    fn stair(&self, s: i32) -> Option<Flight> { self.lane.filter(|l| s >= 0 && s < l.flights).map(|l| l.flight(s)) }
    fn well(&self, s: i32) -> Option<Flight> { self.lane.filter(|l| s > 0 && s <= l.flights).map(|l| l.flight(s - 1)) }
    fn is_lane_cell(&self, s: i32, x: i32, z: i32) -> bool { self.stair(s).is_some_and(|f| f.cell() == (x, z)) || self.well(s).is_some_and(|f| f.cell() == (x, z)) }
    /// Cells taken by the stairs on storey s, feet and heads included; the second one is a stair cell.
    fn lane_cells(&self, s: i32) -> Vec<(i32, i32)> { let mut v = vec![]; match (self.stair(s), self.well(s)) { (Some(a), Some(b)) => v.extend([a.foot(), a.cell(), b.cell(), b.head(), a.head()]), (Some(a), None) | (None, Some(a)) => v.extend([a.foot(), a.cell(), a.head()]), _ => {} } v }
    /// Cell behind panel i of side q.
    fn behind(&self, q: u8, i: i32) -> (i32, i32) { match q { 0 => (i, 0), 1 => (0, i), 2 => (i, self.d - 1), _ => (self.w - 1, i) } }

    fn run(&mut self) {
        if self.b.usage == Use::Ruin { return self.ruin() }
        self.pick_lane(); self.facade(); self.upgrades(); self.levels(); self.shell(); self.linings(); self.roofing(); self.dressing(); self.extras();
        if rooms::ROOMS_ON && !self.b.bare { let doors = self.live_in(); self.place_loot(); self.widen(&doors); self.turn_twins(); self.hang(); self.window_states() } else { self.furniture(); self.place_loot() } self.anchors(); self.lamps() }

    // ------------------------------------------------------------ stairs
    fn pick_lane(&mut self) {
        let (b, w, d, st) = (self.b, self.w, self.d, self.b.storeys); let access = b.roof_access && self.roof == Roof::Flat; let loft = if b.hall { b.loft.clamp(0, d) } else { d };
        let has = |s: i32, z: i32| s == 0 || s >= st || z >= d - loft; let mut best: Option<(f32, Lane)> = None;
        for flights in (1..=(st - 1 + access as i32).max(0)).rev() { if best.is_some() || (b.hall && loft == 0) { continue }
            for dir in 0..4u8 { let v = DV[dir as usize]; for side in [(dir + 1) % 4, (dir + 3) % 4] { if flights == 1 && side != (dir + 1) % 4 { continue } for z in 0..d { for x in 0..w { let lane = Lane { x, z, dir, flights, side }; let (a, c) = ((x - v.0, z - v.1), (x + v.0, z + v.1)); if !(0..flights.min(2)).all(|s| { let f = lane.flight(s); [f.foot(), f.cell(), f.head()].iter().all(|c| self.inside(c.0, c.1)) }) { continue }
                if !(0..flights).all(|s| { let f = lane.flight(s); has(s, f.foot().1) && has(s + 1, f.head().1) && has(s, f.z) }) { continue } let _ = c;
                // the front needs a door somewhere that is not the stair cell
                if z == 0 && !(0..w).any(|i| i != x && !self.neighbour(0, i, 0)) { continue }
                let mid_front = z == 0 && w > 1 && (x as f32 - (w - 1) as f32 * 0.5).abs() < 0.9; let along_x = v.0 != 0; let mut k = self.rng.range(0.0, 1.6);
                if along_x { if z == d - 1 && d > 1 { k += 3.0 } else if z == 0 && d > 1 { k -= 4.0 } else if d > 2 { k -= 1.5 } } else { if x == 0 || x == w - 1 { k += 2.6 } else { k -= 1.5 } if dir == 2 { k += 0.8 } }
                if mid_front && !b.hall { k -= 3.0 } if b.hall && !has(1, a.1) { k += 2.0 }
                if matches!(b.usage, Use::Warehouse | Use::Barn | Use::Garage) && !along_x && w > 2 && x > 0 && x < w - 1 { k -= 3.0 }
                if best.as_ref().is_none_or(|q| k > q.0) { best = Some((k, lane)) } } } } } }
        self.lane = best.map(|b| b.1);
        if self.lane.is_none() && st > 1 { self.open = true } }
    /// Upper storeys only have floors where they can be reached.
    fn has_floor(&self, s: i32, z: i32) -> bool { if s == 0 { return true } if s > self.top() { return false } if s == self.b.storeys { return true } !self.b.hall || z >= self.d - self.b.loft.clamp(0, self.d) }

    // ------------------------------------------------------------ outside walls
    fn facade(&mut self) {
        let (b, w, d) = (self.b, self.w, self.d); let u = b.usage; let sym = |v: &[E], n: i32| -> Vec<E> { (0..n).map(|i| v[(i.min(n - 1 - i)) as usize % v.len()]).collect() };
        let homely = matches!(u, Use::House | Use::Inn | Use::Cabin); let glassy = matches!(u, Use::Office | Use::Lab); let big = matches!(u, Use::Warehouse | Use::Barn | Use::Garage);
        // one rhythm per side, repeated on every storey so openings line up
        let rhythm: [Vec<E>; 4] = std::array::from_fn(|q| { let n = if q % 2 == 0 { w } else { d }; let r = &mut self.rng; use E::*; let v: Vec<E> = match (q, homely, glassy, big) {
            (0, true, ..) => r.pick(&[vec![Win, Win, Win], vec![Win2, Win, Win], vec![Win, Win2, Win], vec![Win2, Win, Win2]]).clone(), (2, true, ..) => r.pick(&[vec![Win, Wall, Win], vec![Win, Win, Wall], vec![Wall, Win, Win]]).clone(),
            (_, true, ..) => { let k = r.chance(0.5); return (0..n).map(|i| if n == 1 || (i % 2 == 0) == k { Win } else { Wall }).collect() }
            (0, _, true, _) => r.pick(&[vec![Win2, Win2], vec![Win2, Win], vec![Win, Win2]]).clone(), (_, _, true, _) => r.pick(&[vec![Win, Win2], vec![Win2, Win], vec![Win, Wall, Win2]]).clone(),
            (0, _, _, true) => vec![Win, Win, Win], (_, _, _, true) => r.pick(&[vec![Wall, Win], vec![Win, Wall]]).clone(),
            (0, ..) => r.pick(&[vec![Win, Win2], vec![Win2, Win], vec![Win, Win, Win2]]).clone(), _ => r.pick(&[vec![Wall, Win], vec![Win, Wall, Win]]).clone() }; sym(&v, n) });
        for s in 0..b.storeys { let mut e: [Vec<E>; 4] = rhythm.clone(); for q in 0..4u8 { for i in 0..side_len(b, q) { let c = self.behind(q, i); let v = &mut e[q as usize][i as usize];
            if self.neighbour(q, i, s) { *v = E::Party; continue }
            if s == 0 && q == 0 && u == Use::Shop { *v = E::Win2 }
            // a big opening behind a stair flank or low stair end would look straight into the stringer: keep it small
            if self.is_lane_cell(s, c.0, c.1) && *v == E::Win2 { *v = E::Win } } } self.ext.push(e) }
        // entrances
        let ok = |a: &Self, q: u8, i: i32| { let c = a.behind(q, i); a.ext[0][q as usize][i as usize] != E::Party && !a.is_lane_cell(0, c.0, c.1) };
        let mut front: Vec<i32> = (0..w).filter(|i| ok(self, 0, *i)).collect(); let mid = (w - 1) as f32 * 0.5; let lean = if self.rng.chance(0.5) { 0.1 } else { -0.1 }; front.sort_by(|a, b| ((*a as f32 - mid + lean).abs()).total_cmp(&(*b as f32 - mid + lean).abs()));
        let mut used: Vec<(u8, i32)> = vec![]; let mut set = |a: &mut Self, q: u8, i: i32, e: E| { a.ext[0][q as usize][i as usize] = e; used.push((q, i)) };
        if big { let n = match w { 1 => 1, 2 => 1 + self.rng.chance(0.4) as usize, 3 => 1, 4 | 5 => 2, _ => 2 + self.rng.chance(0.5) as usize }.min(front.len()); let wide: Vec<i32> = front[..n].to_vec(); for i in &wide { set(self, 0, *i, E::Wide) }
            if let Some(i) = front[n..].last() { if u != Use::Barn || w > 3 { set(self, 0, *i, E::Door) } } self.front = wide.first().copied().unwrap_or(0) }
        else if let Some(i) = front.first().copied() { let i = if u == Use::House && w >= 4 && front.len() > 2 && self.rng.chance(0.35) { front[2] } else { i }; set(self, 0, i, E::Door); self.front = i }
        let mut other: Vec<(f32, u8, i32)> = vec![]; for q in [2u8, 1, 3] { for i in 0..side_len(b, q) { if ok(self, q, i) { let (n, f) = (side_len(b, q), self.front as f32 / (w - 1).max(1) as f32); let g = i as f32 / (n - 1).max(1) as f32;
            let far = if q == 2 { (f - g).abs() * 0.8 + 1.0 } else { g * 0.8 + 0.3 }; other.push((far + self.rng.range(0.0, 0.7), q, i)) } } } other.sort_by(|a, b| b.0.total_cmp(&a.0));
        let area = w * d; let want = if front.is_empty() { 1 } else { 0 } + if area >= 4 { 1 } else { 0 } + if area >= 12 { 1 } else { 0 } + if area >= 20 { 1 } else { 0 };
        let mut n = 0; let mut last = None; for (_, q, i) in &other { if n >= want { break } if last == Some(*q) && other.iter().any(|o| Some(o.1) != last && o.1 != *q) && area < 20 { continue } let e = if big && n == 0 && area >= 12 && *q == 2 { E::Wide } else { E::Door }; self.ext[0][*q as usize][*i as usize] = e; last = Some(*q); n += 1 } }

    /// Openings that need add-on parts: bay windows, a second way in by exterior stairs, balconies.
    fn upgrades(&mut self) { let b = self.b; let homely = matches!(b.usage, Use::House | Use::Inn | Use::Cabin); let up = self.top() >= 1 && !b.hall && b.storeys >= 2; let glass = |e: E| matches!(e, E::Win | E::Win2);
        if homely && self.has(0, "wall_bay") && self.rng.chance(0.6) { let v: Vec<i32> = (0..self.w).filter(|i| glass(self.ext[0][0][*i as usize]) && !(b.porch && (*i - self.front).abs() < 1) && self.free(0, *i, 1.6)).collect(); if !v.is_empty() { let i = *self.rng.pick(&v); self.ext[0][0][i as usize] = E::Win; self.bay = Some(i); self.take(0, i, 0.6, 1.7) } }
        let want = match b.usage { Use::Shop | Use::Office | Use::Inn | Use::Lab => 0.6, Use::House | Use::Cabin => 0.3, _ => 0.0 };
        if up && self.has(0, "stairs_ext") && self.rng.chance(want) && !b.piles /* its foot is three stone steps that belong in the ground */ { 'o: for q in [2u8, 1, 3] { let n = side_len(b, q); for i in 0..n { let j = if q == 3 { i - 1 } else { i + 1 }; let k = 2 * i - j; if j < 0 || j >= n { continue } let e = &self.ext; let (a, c) = (e[0][q as usize][i as usize], e[0][q as usize][j as usize]); let solid = |e: E| matches!(e, E::Party | E::Door | E::Wide); if solid(a) || solid(c) || e[1][q as usize][i as usize] == E::Party || e[1][q as usize][j as usize] == E::Party { continue } if k >= 0 && k < n && solid(e[0][q as usize][k as usize]) { continue }
            let cell = self.behind(q, j); if self.is_lane_cell(1, cell.0, cell.1) || !self.free(q, i, 4.2) || !self.free(q, j, 4.2) { continue } for z in [i, j] { self.ext[0][q as usize][z as usize] = E::Wall } self.ext[1][q as usize][j as usize] = E::Door; self.outer = Some((q, i, j)); self.take(q, i, 1.2, 2.6); self.take(q, j, 1.2, 2.4); break 'o } } }
        if up && self.has(1, "balcony") && self.outer.is_none() && self.rng.chance(0.55) { let shop = matches!(b.usage, Use::Shop | Use::Inn); let mut v = vec![]; for q in [0u8, 2, 1, 3] { if q == 0 && (b.porch || shop) { continue } for i in 0..side_len(b, q) { let c = self.behind(q, i); if glass(self.ext[1][q as usize][i as usize]) && !self.is_lane_cell(1, c.0, c.1) && self.free(q, i, 2.0) && !(q == 0 && self.bay == Some(i)) { v.push((q, i)) } } if v.len() > 1 { break } } if !v.is_empty() { let (q, i) = *self.rng.pick(&v); self.ext[1][q as usize][i as usize] = E::Door; self.balcony = Some((q, i)) } } }

    // ------------------------------------------------------------ floors, rooms, partitions
    fn levels(&mut self) {
        let st = self.b.storeys; for s in 0..=self.top().max(0) { if s > st { break } let f = if s == st { self.roof_level() } else { self.plan_level(s) }; self.fl.push(f); let k = self.fl.len() - 1; self.prepare(k) } }
    fn merges(&self) -> bool { self.open || matches!(self.b.usage, Use::Barn | Use::Warehouse | Use::Garage) || self.w * self.d - 3 < 1 }
    fn programme(&self, s: i32) -> Vec<(Room, usize)> { use Room::*; let n = (self.w * self.d) as usize; let up = s > 0; match self.b.usage {
        Use::House if up => vec![(Bed, if n > 6 { 2 } else { 1 }), (Bath, 1), (Bed, 1), (Office, 1), (Bed, 2), (Bed, 1), (Storage, 1)], Use::House => vec![(Living, if n >= 6 { 2 + (n > 8) as usize } else { (n / 2).max(1) }), (Kitchen, if n > 8 { 2 } else { 1 }), (Bath, 1), (Bed, 1), (Office, 1), (Bed, 2), (Storage, 1)],
        Use::Cabin if self.open || n <= 2 || (self.lane.is_some() && !up) => vec![(Cabin, n)], Use::Cabin if up => vec![(Bed, n)], Use::Cabin => vec![(Cabin, n - (n / 4).max(1)), (Bed, (n / 4).max(1))],
        Use::Shop if up => vec![(Living, 2), (Kitchen, 1), (Bed, 1), (Bath, 1), (Storage, 2), (Office, 1)], Use::Shop => vec![(Shop, if self.lane.is_some() { n } else { (n * 2).div_ceil(3) }), (Storage, 2), (Office, 1), (Storage, 2)],
        Use::Office => vec![if up { (Office, 2) } else { (Lounge, 2) }, (Office, 2), (Bath, 1), (Office, 3), (Storage, 1), (Office, 2)], Use::Lab => vec![if up { (Office, 2) } else { (Lab, 3) }, (Lab, 3), (Storage, 1), (Office, 1), (Lab, 4), (Bath, 1)],
        Use::Inn if up => vec![(Bed, 1), (Bath, 1), (Bed, 1), (Bed, 1), (Living, 2), (Bed, 1), (Bath, 1), (Bed, 1), (Bed, 1)], Use::Inn => vec![(Lounge, (n * 3 / 5).max(1)), (Kitchen, 1 + (n > 9) as usize), (Storage, 1), (Bath, 1), (Office, 1)],
        Use::Garage if n >= 6 && !up && !self.open => vec![(Work, n - 1), (Office, 1)], Use::Garage => vec![(Work, n)], Use::Warehouse => vec![(Depot, n)], Use::Barn => vec![(Barn, n)], Use::Ruin => vec![(Ruin, n)] } }
    /// Room kind for the staircase when it has a room of its own.
    fn lane_kind(&self, s: i32) -> Room { match (self.b.usage, s) { (Use::Shop, 0) | (Use::Lab, 0) => Room::Storage, (Use::Inn, 0) => Room::Lounge, _ => Room::Hall } }
    fn plan_level(&mut self, s: i32) -> Fl {
        let (w, d) = (self.w, self.d); let nc = (w * d) as usize; let mut room = vec![-1i16; nc]; let mut rooms: Vec<Rm> = vec![]; let mut free: Vec<bool> = (0..nc).map(|i| self.has_floor(s, i as i32 / w)).collect(); let total = free.iter().filter(|f| **f).count();
        let rm = |kind, cells: Vec<(i32, i32)>| Rm { kind, cells, must: vec![], anchor: Vec2::ZERO }; let prog = self.programme(s);
        if self.open || (total < nc && s > 0) || matches!(self.b.usage, Use::Warehouse | Use::Barn) || (self.b.usage == Use::Cabin && self.lane.is_some()) { let k = if total < nc && !matches!(self.b.usage, Use::Barn | Use::Warehouse) { Room::Storage } else if self.open && self.b.usage == Use::House { Room::Cabin } else { prog[0].0 }; let c: Vec<_> = (0..nc).filter(|i| free[*i]).map(|i| (i as i32 % w, i as i32 / w)).collect(); for q in &c { room[self.at(q.0, q.1)] = 0 } rooms.push(rm(k, c)) }
        else { let lane = self.lane_cells(s); let merge = self.merges();
            if !lane.is_empty() && !merge { for c in &lane { let i = self.at(c.0, c.1); room[i] = 0; free[i] = false } rooms.push(rm(self.lane_kind(s), lane.clone())) }
            // rectangles, most constrained cell first; the entrance room comes first on the ground floor
            let mut k = 0; let mut start = if s == 0 { Some((self.front, 0)).filter(|c| free[self.at(c.0, c.1)]) } else { None }; if merge && !lane.is_empty() { start = Some(lane[1]) }
            while free.iter().any(|f| *f) { let c = start.take().unwrap_or_else(|| { let nb = |x: i32, z: i32| DV.iter().filter(|v| self.inside(x + v.0, z + v.1) && free[self.at(x + v.0, z + v.1)]).count(); (0..nc).filter(|i| free[*i]).map(|i| (i as i32 % w, i as i32 / w)).min_by_key(|c| (nb(c.0, c.1), c.1, c.0)).unwrap_or((0, 0)) });
                let (kind, want) = if k < prog.len() { prog[k] } else { let t = &prog[prog.len().saturating_sub(4)..]; t[(k - prog.len()) % t.len()] }; k += 1; let mut best: (f32, [i32; 4]) = (-1e9, [c.0, c.1, c.0, c.1]);
                for z0 in 0..=c.1 { for x0 in 0..=c.0 { for z1 in c.1..d { for x1 in c.0..w { let a = ((x1 - x0 + 1) * (z1 - z0 + 1)) as usize; if a > want.max(1) || !(z0..=z1).all(|z| (x0..=x1).all(|x| free[self.at(x, z)])) { continue }
                    let in_r = |x: i32, z: i32| x >= x0 && x <= x1 && z >= z0 && z <= z1; let orphans = (0..nc).filter(|i| free[*i]).filter(|i| { let (x, z) = (*i as i32 % w, *i as i32 / w); !in_r(x, z) && !DV.iter().any(|v| { let (x, z) = (x + v.0, z + v.1); self.inside(x, z) && free[self.at(x, z)] && !in_r(x, z) }) }).count();
                    let aspect = (x1 - x0 + 1).max(z1 - z0 + 1) as f32 / (x1 - x0 + 1).min(z1 - z0 + 1) as f32; let lane_ok = !merge || lane.iter().all(|c| in_r(c.0, c.1) || k > 1); let q = a as f32 * 2.0 - orphans as f32 * if want > 1 { 1.2 } else { 0.4 } - (aspect - 1.0) * 0.8 - if lane_ok { 0.0 } else { 50.0 } + (x0 * 3 + z0 * 7) as f32 * 0.01; if q > best.0 { best = (q, [x0, z0, x1, z1]) } } } } }
                let [x0, z0, x1, z1] = best.1; let mut cells = vec![]; for z in z0..=z1 { for x in x0..=x1 { cells.push((x, z)) } } if merge && k == 1 { for c in &lane { if !cells.contains(c) { cells.push(*c) } } } for c in &cells { let i = self.at(c.0, c.1); free[i] = false; room[i] = rooms.len() as i16 } rooms.push(rm(kind, cells)) } }
        let mut fl = Fl { s, room, edge: vec![[E::Open; 4]; nc], keep: vec![], rooms, grid: vec![] };
        for z in 0..d { for x in 0..w { let i = self.at(x, z); if fl.room[i] < 0 { continue } for q in 0..4u8 { let v = DV[q as usize]; let (x2, z2) = (x + v.0, z + v.1); fl.edge[i][q as usize] = if !self.inside(x2, z2) { self.ext[s as usize][q as usize][if q % 2 == 0 { x } else { z } as usize] } else { let r = fl.room[self.at(x2, z2)]; if r < 0 { E::Void } else if r == fl.room[i] { E::Open } else { E::Wall } } } } }
        // nobody walks in through the bathroom: trade its use with a room that has no outside door
        if s == 0 { let out: Vec<bool> = fl.rooms.iter().map(|r| r.cells.iter().any(|c| (0..4u8).any(|q| { let v = DV[q as usize]; !self.inside(c.0 + v.0, c.1 + v.1) && matches!(fl.edge[self.at(c.0, c.1)][q as usize], E::Door | E::Wide) }))).collect();
            for a in 0..fl.rooms.len() { if fl.rooms[a].kind != Room::Bath || !out[a] { continue } let swap = (0..fl.rooms.len()).filter(|b| !out[*b] && matches!(fl.rooms[*b].kind, Room::Kitchen | Room::Storage | Room::Office | Room::Bed)).min_by_key(|b| fl.rooms[*b].cells.len()); if let Some(b) = swap.filter(|b| fl.rooms[*b].cells.len() <= 2) { fl.rooms[a].kind = fl.rooms[b].kind; fl.rooms[b].kind = Room::Bath } else { fl.rooms[a].kind = Room::Storage } } }
        self.partitions(&mut fl); fl }
    /// Doors between rooms: cheapest spanning tree first, then a few loops for flow.
    fn partitions(&mut self, fl: &mut Fl) {
        let n = fl.rooms.len(); if n < 2 { return } let mut cand: Vec<(f32, i32, i32, u8, usize, usize)> = vec![]; use Room::*;
        for z in 0..self.d { for x in 0..self.w { for q in [2u8, 3] { let v = DV[q as usize]; let (x2, z2) = (x + v.0, z + v.1); if !self.inside(x2, z2) { continue } let (a, b) = (fl.room[self.at(x, z)], fl.room[self.at(x2, z2)]); if a < 0 || b < 0 || a == b { continue }
            let (a, b) = (a as usize, b as usize); let (ka, kb) = (fl.rooms[a].kind, fl.rooms[b].kind); let has = |k: Room| ka == k || kb == k; let mut c = self.rng.f(); if self.is_lane_cell(fl.s, x, z) || self.is_lane_cell(fl.s, x2, z2) { c += 12.0 } if has(Hall) || has(Lounge) { c -= 0.6 } if ka == Bath || kb == Bath { c += 0.8 } if ka == Bed && kb == Bed { c += 1.5 } if has(Storage) && has(Bed) { c += 1.0 } if has(Kitchen) && has(Living) { c -= 0.5 } cand.push((c, x, z, q, a, b)) } } }
        cand.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut set: Vec<usize> = (0..n).collect(); let mut deg = vec![0; n]; let mut linked: Vec<(usize, usize)> = vec![];
        for pass in 0..2 { for &(c, x, z, q, a, b) in &cand { let (ra, rb) = (set[a], set[b]); let (ka, kb) = (fl.rooms[a].kind, fl.rooms[b].kind); let public = |k: Room| matches!(k, Hall | Living | Lounge | Kitchen | Shop | Storage | Lab | Office | Work); if pass == 0 { if ra == rb { continue } for s in set.iter_mut() { if *s == rb { *s = ra } } } else if c > 6.0 || linked.contains(&(a, b)) || linked.contains(&(b, a)) || deg[a] > 2 || deg[b] > 2 || !(public(ka) && public(kb)) || !self.rng.chance(0.6) { continue }
            linked.push((a, b)); deg[a] += 1; deg[b] += 1; let pair = |k: Room, l: Room| (ka == k && kb == l) || (ka == l && kb == k);
            // open plan where people would knock the wall through
            let e = if c < 6.0 && ((pair(Living, Hall) && self.rng.chance(0.55)) || (pair(Living, Kitchen) && self.rng.chance(0.4)) || (pair(Lounge, Lounge) && self.rng.chance(0.8)) || (pair(Lounge, Hall) && self.rng.chance(0.7)) || (pair(Lab, Lab) && self.rng.chance(0.4))) { E::Open } else { E::Door };
            let v = DV[q as usize]; let (i, j) = (self.at(x, z), self.at(x + v.0, z + v.1)); fl.edge[i][q as usize] = e; fl.edge[j][(q as usize + 2) % 4] = e; } } }
    fn roof_level(&mut self) -> Fl { let (w, d) = (self.w, self.d); let nc = (w * d) as usize; let well = self.well(self.b.storeys); let hut = well.map_or((-1, -1), |l| l.cell()); let dir = well.map_or(0, |l| l.dir); let cells: Vec<_> = (0..nc as i32).map(|i| (i % w, i / w)).filter(|c| *c != hut).collect(); let mut room = vec![0i16; nc]; if self.inside(hut.0, hut.1) { room[self.at(hut.0, hut.1)] = -1 } let mut edge = vec![[E::Open; 4]; nc];
        for c in &cells { let i = self.at(c.0, c.1); for q in 0..4u8 { let v = DV[q as usize]; let n = (c.0 + v.0, c.1 + v.1); if !self.inside(n.0, n.1) { edge[i][q as usize] = E::Wall } else if n == hut { edge[i][q as usize] = if (q + 2) % 4 == dir { E::Door } else { E::Wall } } } }
        Fl { s: self.b.storeys, room, edge, keep: vec![], rooms: vec![Rm { kind: Room::Roof, cells, must: vec![], anchor: Vec2::ZERO }], grid: vec![] } }

    /// Occupancy grid, keep-clear zones and must-connect points of a level.
    fn prepare(&mut self, f: usize) {
        let (gw, gh) = (self.w * 20, self.d * 20); let (w, d) = (self.w, self.d); let s = self.fl[f].s; let (stair, well) = (self.stair(s), self.well(s)); let mut fl = std::mem::replace(&mut self.fl[f], Fl { s, room: vec![], edge: vec![], keep: vec![], rooms: vec![], grid: vec![] }); fl.grid = vec![0; (gw * gh) as usize];
        let mut mark = |r: R| mark_rect(&mut fl.grid, gw, gh, r, 1);
        for z in 0..d { for x in 0..w { let i = (z * w + x) as usize; if fl.room[i] < 0 { continue } let c = self.cell_mid(x, z); for q in 0..4u8 { let e = fl.edge[i][q as usize]; let line = c + nv(q) * 2.5; let t = tv(q); let seg = |a: f32, b: f32| R::new(line + t * a - nv(q) * 0.13, line + t * b + nv(q) * 0.13).grow(CLEAR);
            match e { E::Open => {} E::Door | E::Wide => { let h = if e == E::Wide { 1.6 } else { 0.65 }; mark(seg(-2.5, -h)); mark(seg(h, 2.5)); fl.keep.push(R::new(line + t * (h + 0.03), line - t * (h + 0.03) - nv(q) * if e == E::Wide { 1.9 } else if (0..w).contains(&(x + DV[q as usize].0)) && (0..d).contains(&(z + DV[q as usize].1)) { 1.45 } else { 1.75 })); fl.rooms[fl.room[i] as usize].must.push(line - nv(q) * 0.62) } _ => mark(seg(-2.5, 2.5)) }
            if e == E::Open { let v = DV[q as usize]; let j = ((z + v.1) * w + x + v.0) as usize; if fl.room[j] != fl.room[i] { fl.rooms[fl.room[i] as usize].must.push(line - nv(q) * 0.3); fl.keep.push(R::new(line + t * 0.8, line - t * 0.8 - nv(q) * 1.2)) } } } } }
        let room_of = |c: (i32, i32)| fl.room[(c.1 * w + c.0) as usize];
        if let Some(l) = stair { let c = self.cell_mid(l.x, l.z); let (n, t) = (nv(l.dir), tv(l.dir)); mark(R::new(c + t * (1.0 + CLEAR) - n * 2.45, c - t * (1.0 + CLEAR) + n * 2.45)); let a = room_of(l.foot());
            if a >= 0 { fl.keep.push(R::new(c - n * 2.5 + t * 1.25, c - n * 5.2 - t * 1.25)); fl.rooms[a as usize].must.push(c - n * 3.1) } if room_of(l.cell()) >= 0 { fl.keep.push(R::new(c - 2.5, c + 2.5)) } }
        if let Some(l) = well { let c = self.cell_mid(l.x, l.z); let (n, t) = (nv(l.dir), tv(l.dir)); let here = room_of(l.cell()) >= 0; if here { mark(R::new(c + t * (1.24 + CLEAR) - n * (2.34 + CLEAR), c - t * (1.24 + CLEAR) + n * 2.45)); fl.keep.push(R::new(c - 2.5, c + 2.5)) } let a = room_of(l.head());
            if a >= 0 { fl.keep.push(R::new(c + n * 2.5 + t * 1.25, c + n * 5.2 - t * 1.25)); fl.rooms[a as usize].must.push(c + n * 3.1) } }
        // drop requirements that the empty shell already fails (never expected), snap the rest onto free grid points
        for r in 0..fl.rooms.len() { let m = std::mem::take(&mut fl.rooms[r].must); let m: Vec<Vec2> = m.into_iter().filter_map(|p| snap(&fl, gw, gh, w, r, p)).collect(); fl.rooms[r].must = m; }
        self.fl[f] = fl; }

    // ------------------------------------------------------------ shell
    /// Panel for a wall without an opening. On brick the street sees a closed window there, and neighbours differ; every third house has one that is walled up.
    fn closed_window(&self, s: i32, q: u8, i: i32) -> &'static str {
        if self.style(s) != "brick" || !self.has(s, "wall_drapes") { return "wall" } let seed = self.b.seed;
        if s == 0 && seed % 3 == 0 && q as u64 == seed / 3 % 4 && self.ext[0][q as usize].iter().position(|e| *e == E::Wall) == Some(i as usize) { return "wall_bricked" }
        ["wall", "wall_drapes", "wall_ajar", "wall_blind"][((seed / 12 % 4) as usize + i as usize + s as usize * 2 + q as usize * 3) % 4]
    }
    fn shell(&mut self) {
        let (b, w, d) = (self.b, self.w, self.d); let t = self.tint;
        for s in 0..b.storeys { let y = s as f32 * 4.0;
            for z in 0..d { for x in 0..w { if !self.has_floor(s, z) || (s > 0 && s > self.top()) { continue } let c = self.cell_mid(x, z); let p = vec3(c.x, y, c.y); if s == 0 { if !self.b.piles { self.part(0, "foundation", p - Vec3::Y * 0.05, 0, WHITE) } self.part(0, "floor", p, 0, WHITE) } else if let Some(l) = self.well(s).filter(|l| l.cell() == (x, z)) { self.part(s, "floor_stairwell", p, l.dir, WHITE) } else { self.part(s, "floor", p, 0, WHITE) } } }
            for q in 0..4u8 { for i in 0..side_len(b, q) { let e = self.ext[s as usize][q as usize][i as usize]; let p = panel(b, q, i); let n = match e { E::Party => { if self.party.other_wall(self.n, edge_key(b, q, i, b.lvl() + s)).is_some_and(|o| (o as usize) < self.n) { continue } "inner_wall" } E::Win if s == 0 && q == 0 && self.bay == Some(i) => "wall_bay", E::Win => "wall_window", E::Win2 => "wall_window2", E::Door => "wall_door", E::Wide => "wall_wide", _ => self.closed_window(s, q, i) }; self.part(s, n, vec3(p.x, y, p.y), q, if e == E::Party { WHITE } else { t }) } }
            // corner posts, plus pilasters that give long masonry and sheet-metal fronts a rhythm
            for z in 0..=d { for x in 0..=w { let k = vert_key(b, x, z, b.lvl() + s); let corner = (x == 0 || x == w) && (z == 0 || z == d); let own = self.party.post.get(&k); let pil = !corner && own.is_none() && w >= 4 && matches!(self.style(s), "brick" | "industrial" | "modern") && (z == 0 || z == d) && (x % 2 == 0 && w % 2 == 0 || w % 3 == 0 && x % 3 == 0) && [x - 1, x].iter().all(|i| self.ext[s as usize][if z == 0 { 0 } else { 2 }][*i as usize] != E::Party);
                let at = vec3(x as f32 * 5.0, y, z as f32 * 5.0); if pil && self.has(s, "pilaster") { self.part(s, "pilaster", at, if z == 0 { 0 } else { 2 }, t); continue }
                if !(corner && own == Some(&(self.n as u32))) && !pil { continue }
                // at a free outside corner the post keeps out of the room; where a neighbour touches, or a side is open, it stays square
                let (north, west) = (z == 0, x == 0); let side = |q: u8, i: i32| { let e = self.ext[s as usize][q as usize][i as usize]; e == E::Party || !wallish(e) }; let g = b.to_world(at.x, 0.0, at.z);
                let free = corner && !side(if north { 0 } else { 2 }, (x - 1).max(0)) && !side(if west { 1 } else { 3 }, (z - 1).max(0)) && !self.party.rects.iter().enumerate().any(|(n, r)| n != self.n && g.x > r.0.x - 0.2 && g.x < r.1.x + 0.2 && g.z > r.0.y - 0.2 && g.z < r.1.y + 0.2);
                if free && self.has(s, "corner_l") { self.part(s, "corner_l", at, match (north, west) { (true, true) => 0, (false, true) => 1, (false, false) => 2, (true, false) => 3 }, t) } else { self.part(s, "corner", at, 0, t) } } } }
        // partitions
        for f in 0..self.fl.len() { let s = self.fl[f].s; if s >= b.storeys { continue } for z in 0..d { for x in 0..w { let i = self.at(x, z); if self.fl[f].room[i] < 0 { continue } for q in 0..4u8 { let e = self.fl[f].edge[i][q as usize]; let v = DV[q as usize]; let line = self.cell_mid(x, z) + nv(q) * 2.5; let p = vec3(line.x, s as f32 * 4.0, line.y);
            if !self.inside(x + v.0, z + v.1) { continue } if q >= 2 && matches!(e, E::Wall | E::Door) { self.part(s, if e == E::Door { "inner_door" } else { "inner_wall" }, p, q, WHITE) }
            // loft railing, open where the stairs arrive
            if e == E::Void && !self.is_lane_cell(s, x + v.0, z + v.1) { self.part(s, "parapet", p, q, t) } } } } }
        for s in 0..self.top() { if let Some(l) = self.stair(s) { let c = self.cell_mid(l.x, l.z); self.part(s, "stairs", vec3(c.x, s as f32 * 4.0, c.y), l.dir, WHITE) } } }

    // ------------------------------------------------------------ room linings
    /// One lining per wall face and room: position and yaw of the panel seen from this room, so both sides of a partition and of a party wall get their own.
    fn linings(&mut self) {
        if !self.is_lined() { return } let mut nth: HashMap<&'static str, u32> = HashMap::new(); let seed = self.b.seed as u32;
        for f in 0..self.fl.len() { let s = self.fl[f].s; if s >= self.b.storeys || !["suburb", "brick", "modern"].contains(&self.style(s)) { continue }
            let dress: Vec<Option<(&'static str, [u8; 3])>> = self.fl[f].rooms.iter().map(|r| finish_of(r.kind).map(|m| { let n = nth.entry(m).or_insert(0); let t = lining_tint(m, seed.wrapping_add(if m == "bed" { *n } else { *n * 3 })); *n += 1; (m, t) })).collect();
            for z in 0..self.d { for x in 0..self.w { let i = self.at(x, z); if s > 0 && !self.has_floor(s, z) { continue }
                // the cell of the stairs belongs to the room it opens into
                let mut room = self.fl[f].room[i]; if room < 0 { for q in 0..4usize { let v = DV[q]; if self.inside(x + v.0, z + v.1) && !wallish(self.fl[f].edge[i][q]) { room = room.max(self.fl[f].room[self.at(x + v.0, z + v.1)]) } } }
                let Some((m, t)) = (if room < 0 { Some(("hall", lining_tint("hall", seed))) } else { dress[room as usize] }) else { continue };
                for q in 0..4u8 { let v = DV[q as usize]; let k = if q % 2 == 0 { x } else { z }; let part = if self.inside(x + v.0, z + v.1) { match self.fl[f].edge[i][q as usize] { E::Wall => "inner_wall", E::Door => "inner_door", _ => continue } } else { match self.ext[s as usize][q as usize][k as usize] { E::Open | E::Void => continue, E::Party => "inner_wall", E::Win if s == 0 && q == 0 && self.bay == Some(k) => "wall_bay", E::Win => "wall_window", E::Win2 => "wall_window2", E::Door => "wall_door", E::Wide => "wall_wide", E::Wall => "wall" } };
                    let p = self.cell_mid(x, z) + nv(q) * 2.5; self.part(s, &format!("lining_{m}_{part}"), vec3(p.x, s as f32 * 4.0, p.y), q, t) } } } } }

    // ------------------------------------------------------------ roofs
    fn roofing(&mut self) {
        let (b, w, d, st) = (self.b, self.w, self.d, self.b.storeys); let y = st as f32 * 4.0; let (t, rt) = (self.tint, self.roof_tint); let lv = b.lvl() + st; let last = st - 1;
        let ceiling = self.roof != Roof::Flat && !self.open;
        for z in 0..d { for x in 0..w { let c = self.cell_mid(x, z); if ceiling { self.part(last, "floor", vec3(c.x, y, c.y), 0, WHITE) } let q = match self.roof { Roof::Flat => { if let Some(l) = self.well(st).filter(|l| l.cell() == (x, z)) { self.part(last, "floor_stairwell", vec3(c.x, y, c.y), l.dir, WHITE) } else { self.part(last, "roof_flat", vec3(c.x, y - 0.25, c.y), 0, rt) } continue } Roof::Shed => 2, Roof::Gable if self.across => if x % 2 == 0 { 1 } else { 3 }, Roof::Gable => if z % 2 == 0 { 0 } else { 2 } }; let (at, run) = if self.across { (z, d) } else { (x, w) }; self.cover(last, "roof_slope", vec3(c.x, y, c.y), q, at, run, rt) } }
        if self.roof == Roof::Gable { let (pairs, run) = if self.across { (w / 2, d) } else { (d / 2, w) }; for p in 0..pairs { for i in 0..run { let (a, c) = (p as f32 * 10.0 + 5.0, i as f32 * 5.0 + 2.5); let (x, z) = if self.across { (a, c) } else { (c, a) }; self.cover(last, "roof_ridge", vec3(x, y + 2.5, z), self.across as u8, i, run, rt) } } }
        let mut ends: std::collections::BTreeMap<(i32, i32), u8> = Default::default();
        for q in 0..4u8 { for i in 0..side_len(b, q) { let k = edge_key(b, q, i, lv); if self.party.other_wall(self.n, k).is_some() || self.party.front.get(&k).is_some_and(|o| *o as usize != self.n && !(self.roof == Roof::Shed && q == 0 && (*o as usize) > self.n)) { continue } let p = panel(b, q, i); let rim = self.party.other_rim(self.n, k).map(|o| o as usize); let gable_end = |a: bool| if a { q % 2 == 0 } else { q % 2 == 1 };
            match self.roof {
                Roof::Flat => { // the neighbour's gable already closes this edge, or an earlier flat roof put its parapet here
                    if self.well(st).is_some_and(|l| self.behind(q, i) == l.cell()) || rim.is_some_and(|o| self.party.roofs[o].0 != Roof::Flat || o < self.n) { continue } self.part(last, "parapet", vec3(p.x, y, p.y), q, t); let h = tv(q) * 2.5; for e in [p + h, p - h] { let k = (e.x.round() as i32, e.y.round() as i32); if (k.0 == 0 || k.0 == w * 5) && (k.1 == 0 || k.1 == d * 5) { *ends.entry(k).or_insert(0) += 1 } } }
                Roof::Gable => { if !gable_end(self.across) { continue } let up = if i % 2 == 0 { 1.0 } else { -1.0 }; let along = if q % 2 == 0 { Vec2::X } else { Vec2::Y } * up; let same = rim.filter(|o| self.party.roofs[*o].0 == Roof::Gable); if same.is_some_and(|o| o < self.n) { continue } self.part(last, if tv(q).dot(along) > 0.0 { "gable_l" } else { "gable_r" }, vec3(p.x, y, p.y), q, t) }
                Roof::Shed => match q { 0 => self.part(last, "wall", vec3(p.x, y, p.y), 0, t), 2 => {} _ => if rim.is_none_or(|o| o > self.n) { self.part(last, if tv(q).y < 0.0 { "gable_l" } else { "gable_r" }, vec3(p.x, y, p.y), q, t) } } } } }
        for (k, _) in ends.into_iter().filter(|e| e.1 == 2) { self.part(last, "parapet_corner", vec3(k.0 as f32, y, k.1 as f32), 0, t) }
        // posts cover the raw ends of a false front
        if self.roof == Roof::Shed { for x in [0, w] { if !self.party.post.contains_key(&vert_key(b, x, 0, lv)) { self.part(last, "corner", vec3(x as f32 * 5.0, y, 0.0), 0, t) } } }
        // stair hut on accessible roofs
        if let Some(l) = self.well(st) { let c = self.cell_mid(l.x, l.z); let win = self.rng.below(2) as u8 * 2 + 1; for k in 0..4u8 { let q = (l.dir + k) % 4; let mut e = c + nv(q) * 2.5; let v = DV[q as usize]; if !self.inside(l.x + v.0, l.z + v.1) { let i = if q % 2 == 0 { l.x } else { l.z }; let key = edge_key(b, q, i, lv); if self.party.other_wall(self.n, key).is_some() { continue } /* a neighbour's gable or parapet may stand on this very line */ if self.party.other_rim(self.n, key).is_some() { e -= nv(q) * 0.2 } } self.part(st, if k == 0 { "wall_door" } else if k == win { "wall_window" } else { "wall" }, vec3(e.x, y, e.y), q, t) }
            for (sx, sz) in [(0, 0), (1, 0), (0, 1), (1, 1)] { if self.party.post.contains_key(&vert_key(b, l.x + sx, l.z + sz, lv)) { continue } self.part(st, "corner", vec3((l.x + sx) as f32 * 5.0, y, (l.z + sz) as f32 * 5.0), 0, t) } self.part(st, "roof_flat", vec3(c.x, y + 4.0, c.y), 0, rt) } }

    /// Porch, chimney, awnings, signs.
    fn dressing(&mut self) {
        let b = self.b; let y = b.storeys as f32 * 4.0; let door = panel(b, 0, self.front); let front_ok = !matches!(self.ext[0][0][self.front as usize], E::Party); let mut head = 2.6f32;
        if b.porch && front_ok { self.part(0, "porch", vec3(door.x, 0.0, door.y), 0, self.roof_tint); head = 9.0 }
        let kit = |n: &str| { let k = format!("kit/{}/{n}", b.style); self.dims.0.get(k.as_str()).copied() };
        if let (Some((lo, hi)), true) = (kit("awning"), b.usage == Use::Shop || (b.usage == Use::Inn && !b.porch)) { let ay = if lo.y > 1.8 { 0.0 } else { 2.62 - lo.y }; head = head.max(ay + hi.y); for i in 0..self.w { if i == self.front && b.porch || self.ext[0][0][i as usize] == E::Party || (b.usage == Use::Inn && i != self.front) { continue } let p = panel(b, 0, i); let a = self.accent; self.part(0, "awning", vec3(p.x, ay, p.y), 0, a) } }
        if let (Some((lo, hi)), true, true) = (kit("sign_blank"), front_ok, matches!(b.usage, Use::Shop | Use::Garage | Use::Inn | Use::Warehouse | Use::Lab)) { let tall = hi.y - lo.y; let base = if self.roof == Roof::Shed { y + 0.9 } else if head + 0.08 + tall < 3.98 && self.ext[0][0][self.front as usize] == E::Door { (head + 0.12).max(2.95) } else if b.storeys == 1 && self.roof == Roof::Flat { y - tall * 0.5 + 0.35 } else if head < 4.0 { 3.98 - tall } else { f32::NAN };
            if !base.is_nan() { let x = if self.roof == Roof::Shed && self.w % 2 == 1 { self.w as f32 * 2.5 } else { door.x }; let a = self.accent; self.part(0, "sign_blank", vec3(x, base - lo.y, -0.17 - hi.z), 0, a) } }
        let hearth = match b.usage { Use::House | Use::Cabin | Use::Inn => 0.85, Use::Shop if b.style == "brick" => 0.6, _ => 0.0 };
        if let (Some((lo, _)), true) = (kit("chimney"), self.rng.chance(hearth) && !self.open) { let end = if self.rng.chance(0.5) { 1.35 } else { self.across_len() - 1.35 }; let (u, v, base) = match self.roof { Roof::Gable => (end, 5.0 + 1.35, 1.9), Roof::Shed => (end, 2.2, 1.45), Roof::Flat => (end, (if self.across { self.w } else { self.d }) as f32 * 5.0 - 1.2, 0.0) }; let (x, z) = if self.across { (v, u) } else { (u, v) };
            let sink = if lo.y > -0.1 && self.roof != Roof::Flat { 0.3 } else { 0.0 }; if !(self.roof == Roof::Flat && self.top() == b.storeys) { self.part(b.storeys - 1, "chimney", vec3(x, y + base - sink, z), self.across as u8, WHITE) } } }
    /// Everything that keeps the box from reading as a box: dormers, lean-tos, pipes, hoods, small awnings, coolers, vents, aerials, door leaves.
    fn extras(&mut self) {
        let (b, w, d) = (self.b, self.w, self.d); let n = b.storeys; let y = n as f32 * 4.0; let (t, rt, ac) = (self.tint, self.roof_tint, self.accent); let homely = matches!(b.usage, Use::House | Use::Inn | Use::Cabin); let awn = b.usage == Use::Shop || (b.usage == Use::Inn && !b.porch);
        if let Some((q, i, j)) = self.outer { self.on(0, "stairs_ext", q, i, t); self.on(1, "landing", q, j, t) } if let Some((q, i)) = self.balcony { self.on(1, "balcony", q, i, t) }
        // door leaves, standing ajar; colliders belong to whoever makes doors work
        for s in 0..n { if !self.has(s, "door_panel") { continue } for q in 0..4u8 { for i in 0..side_len(b, q) { if self.ext[s as usize][q as usize][i as usize] != E::Door || !(s == 0 || s <= self.top()) { continue } let p = panel(b, q, i) - tv(q) * 0.63; self.part(s, "door_panel", vec3(p.x, s as f32 * 4.0, p.y), q, WHITE); if let Some(x) = self.parts.last_mut() { x.yaw -= 1.9; x.door = true }
            if s == 0 && self.has(0, "hood") && !(q == 0 && (b.porch || awn)) { self.on(0, "hood", q, i, rt) } } } }
        let eaves: [u8; 2] = if self.roof == Roof::Gable && self.across { [1, 3] } else { [0, 2] }; let flat = self.roof == Roof::Flat;
        if self.has(0, "downpipe") && self.roof != Roof::Shed && self.rng.chance(if matches!(b.style, "barn" | "cabin") { 0.4 } else { 0.9 }) { for q in eaves { let i = if q == 0 || q == 3 { 0 } else { side_len(b, q) - 1 }; if (0..n).any(|s| self.ext[s as usize][q as usize][i as usize] == E::Party) || (0..2).any(|k| self.outer.is_some_and(|o| o.0 == q && [o.1, o.2][k] == i)) || self.ext[0][q as usize][i as usize] == E::Wide { continue }
            for s in 0..n { let top = s == n - 1; let m = match (top, s == 0, flat) { (true, true, false) => "downpipe_one", (true, true, true) => "downpipe_hopper_one", (true, false, false) => "downpipe_top", (true, false, true) => "downpipe_hopper", (false, true, _) => "downpipe_foot", _ => "downpipe" }; self.on(s, m, q, i, WHITE) } } }
        if self.roof == Roof::Gable && self.has(n - 1, "dormer") && n <= 2 && (homely || matches!(b.usage, Use::Shop | Use::Office)) && self.rng.chance(0.62) { let run = if self.across { d } else { w }; let two = run >= 3 && self.rng.chance(0.6); for i in 0..run { let on = if two { i == 0 || i == run - 1 } else if run % 2 == 1 { i == run / 2 } else { run == 2 || i == 1 || i == run - 2 }; if !on { continue } let c = if self.across { self.cell_mid(0, i) } else { self.cell_mid(i, 0) }; self.part(n - 1, "dormer", vec3(c.x, y, c.y), if self.across { 1 } else { 0 }, rt) } }
        if self.has(0, "leanto") && (homely || matches!(b.usage, Use::Barn | Use::Garage | Use::Shop)) && self.rng.chance(0.5) { let mut v = vec![]; for q in [1u8, 3, 2] { for i in 0..side_len(b, q) { if self.ext[0][q as usize][i as usize] == E::Wall && self.free(q, i, 3.6) && self.outer.is_none_or(|o| o.0 != q) { v.push((q, i)) } } } if !v.is_empty() { let (q, i) = *self.rng.pick(&v); self.on(0, "leanto", q, i, WHITE); self.take(q, i, 1.0, 2.0) } }
        if n > 1 && self.has(1, "awning_small") && matches!(b.usage, Use::Shop | Use::Inn | Use::House) && self.rng.chance(0.4) { for i in 0..w { if self.ext[1][0][i as usize] == E::Win { self.on(1, "awning_small", 0, i, ac) } } }
        let mut left = 2; for s in (0..n).rev() { for q in [2u8, 1, 3] { for i in 0..side_len(b, q) { if left == 0 || self.ext[s as usize][q as usize][i as usize] != E::Wall || self.outer.is_some_and(|o| o.0 == q) || self.annex.len() > 3 || !self.rng.chance(0.4) { continue } let m = if !homely && self.rng.chance(0.6) { "cooler" } else { "vent_wall" }; if s == 0 && m == "cooler" || !self.has(s, m) { continue } self.on(s, m, q, i, WHITE); left -= 1 } } }
        let (ry, u) = match self.roof { Roof::Flat => (y, 0.0), _ => (y + 2.82, 0.0f32) }; let _ = u; if self.has(n - 1, "aerial") && self.roof != Roof::Shed && self.top() < n && self.rng.chance(0.6) { let k = if self.rng.chance(0.5) { 1.4 } else { self.across_len() - 1.4 }; let (x, z) = if flat { (k, d as f32 * 5.0 - 1.6) } else if self.across { (5.0, k) } else { (k, 5.0) }; self.part(n - 1, "aerial", vec3(x, ry, z), 0, WHITE) }
        if flat && self.has(n - 1, "vent_roof") && self.top() < n && w * d > 1 { let mut set: Vec<Vec2> = self.parts.iter().filter(|p| p.name.ends_with("/aerial")).map(|p| vec2(p.p.x, p.p.z)).collect(); for _ in 0..if w * d > 5 { 2 } else { 1 } { let mut at = || vec2(self.rng.range(1.6, w as f32 * 5.0 - 1.6), self.rng.range(1.6, d as f32 * 5.0 - 3.0)); let mut c = at(); for _ in 0..12 { if set.iter().all(|o| o.distance(c) > 2.5) { break } c = at() } if set.iter().any(|o| o.distance(c) <= 2.5) { continue } set.push(c); let (x, z) = (c.x, c.y); self.part(n - 1, "vent_roof", vec3(x, y, z), 0, WHITE) } } }
    /// One lamp per room under a real ceiling.
    fn lamps(&mut self) { if self.b.usage == Use::Ruin { return } for f in 0..self.fl.len() { let s = self.fl[f].s; if s >= self.b.storeys || !self.has(s, "ceiling_light") { continue } let top = s + 1 == self.b.storeys; if if top { self.open && self.roof != Roof::Flat } else { !self.has_floor(s + 1, 0) || s + 1 > self.top() } { continue }
        for r in 0..self.fl[f].rooms.len() { let a = self.fl[f].rooms[r].anchor; let c = self.fl[f].rooms[r].cells.iter().copied().filter(|c| !self.is_lane_cell(s, c.0, c.1)).min_by(|p, q| self.cell_mid(p.0, p.1).distance(a).total_cmp(&self.cell_mid(q.0, q.1).distance(a))); if let Some(c) = c { let p = self.cell_mid(c.0, c.1); self.part(s, "ceiling_light", vec3(p.x, s as f32 * 4.0 + if top && self.roof == Roof::Flat { 3.72 } else { 3.75 }, p.y), 0, WHITE) } } } }
    fn across_len(&self) -> f32 { (if self.across { self.d } else { self.w }) as f32 * 5.0 }

    // ------------------------------------------------------------ placement engine
    fn gdim(&self) -> (i32, i32) { (self.w * 20, self.d * 20) }
    fn foot(&self, name: &str, p: Vec2, yaw: f32) -> R { let (lo, hi) = self.dims.of(name); let (s, c) = yaw.sin_cos(); let mut r = R { lo: Vec2::splat(1e9), hi: Vec2::splat(-1e9) }; for x in [lo.x, hi.x] { for z in [lo.z, hi.z] { let q = p + vec2(c * x + s * z, -s * x + c * z); r.lo = r.lo.min(q); r.hi = r.hi.max(q) } } r }
    /// Inside the room, clear of its walls by the given extra margin.
    fn fits(&self, f: usize, r: usize, a: &R, gap: f32) -> bool { let fl = &self.fl[f]; let (x0, z0, x1, z1) = ((a.lo.x / 5.0).floor() as i32, (a.lo.y / 5.0).floor() as i32, (a.hi.x / 5.0).floor() as i32, (a.hi.y / 5.0).floor() as i32);
        for z in z0..=z1 { for x in x0..=x1 { if !self.inside(x, z) || fl.room[self.at(x, z)] != r as i16 { return false } let c = self.cell_mid(x, z); for q in 0..4u8 { let e = fl.edge[self.at(x, z)][q as usize]; if e == E::Open { let v = DV[q as usize]; if fl.room[self.at(x + v.0, z + v.1)] == r as i16 { continue } } let reach = match q { 0 => c.y - a.lo.y, 1 => c.x - a.lo.x, 2 => a.hi.y - c.y, _ => a.hi.x - c.x }; if reach > 2.5 - self.inset(x, z, q, e) + 0.005 - gap { return false } } } } true }
    fn inset(&self, x: i32, z: i32, q: u8, e: E) -> f32 { let v = DV[q as usize]; if e == E::Void { 0.35 } else if e == E::Open { 0.05 } else if self.inside(x + v.0, z + v.1) { 0.125 } else { 0.19 } }
    fn put(&mut self, f: usize, r: usize, name: &'static str, p: Vec2, q: u8, jit: f32, o: Opt) -> Option<usize> {
        let yaw = (q & 3) as f32 * FRAC_PI_2 + jit; let a = self.foot(name, p, yaw); if o.y > 0.0 { self.items.push(Item { name, fl: f, room: r, p, y: o.y, yaw, tint: o.tint, r: a, solid: false, loot: None }); return Some(self.items.len() - 1) }
        if !self.fits(f, r, &a, if o.gap > 0.1 { o.gap } else { 0.0 }) { return None } let g = a.grow(o.gap); if o.solid && self.fl[f].keep.iter().any(|k| k.hits(&a)) || !o.solid && self.pit(self.fl[f].s).is_some_and(|k| k.hits(&a)) { return None }
        if self.items.iter().any(|i| i.fl == f && i.y == 0.0 && i.solid == o.solid && i.r.hits(&g)) || self.pinched(f, name, &a, yaw) { return None }
        if o.solid { let (gw, gh) = self.gdim(); mark_rect(&mut self.fl[f].grid, gw, gh, a.grow(CLEAR), 1); let n = self.fl[f].rooms[r].must.len(); if o.loot.is_some() { let front = p + nv(q) * (-self.dims.of(name).0.z + CLEAR + 0.15); let ok = snap(&self.fl[f], gw, gh, self.w, r, front).filter(|m| m.distance(p) < 1.2); if let Some(m) = ok { self.fl[f].rooms[r].must.push(m) } else { mark_rect(&mut self.fl[f].grid, gw, gh, a.grow(CLEAR), -1); return None } }
            if !connected(&self.fl[f], gw, gh, self.w, r) { self.fl[f].rooms[r].must.truncate(n); mark_rect(&mut self.fl[f].grid, gw, gh, a.grow(CLEAR), -1); return None } }
        self.items.push(Item { name, fl: f, room: r, p, y: 0.0, yaw, tint: o.tint, r: a, solid: o.solid, loot: o.loot }); Some(self.items.len() - 1) }
    /// The open stairwell in the floor of storey s, with its rail: no carpet over it.
    fn pit(&self, s: i32) -> Option<R> { let l = self.well(s)?; let c = self.cell_mid(l.x, l.z); let (n, t) = (nv(l.dir), tv(l.dir)); Some(R::new(c + t * 1.3 - n * 2.4, c - t * 1.3 + n * 2.4)) }
    /// A lamp post in front of a tall piece, or in the corner beside it: whoever comes down between the two is held there.
    fn pinched(&self, f: usize, name: &str, a: &R, yaw: f32) -> bool {
        let lamp = |n: &str| n == "clutter/floor_lamp"; let tall = |n: &str| !lamp(n) && self.dims.of(n).1.y > 1.6;
        let front = |r: &R, yaw: f32| { let q = (yaw / FRAC_PI_2).round().rem_euclid(4.0) as u8; let (n, t) = (nv(q), tv(q)); let (m, h) = (r.mid(), (r.hi - r.lo) * 0.5); let (deep, wide) = (h.dot(n.abs()), h.dot(t.abs()) + 0.3); R::new(m - n * deep + t * wide, m + n * (deep + 0.9) - t * wide) };
        let mut near = self.items.iter().filter(|i| i.fl == f && i.solid && i.y == 0.0);
        if lamp(name) { near.any(|i| tall(i.name) && front(&i.r, i.yaw).hits(a)) } else { tall(name) && { let z = front(a, yaw); near.any(|i| lamp(i.name) && z.hits(&i.r)) } } }
    /// Drop everything placed after the first `n` items.
    fn undo(&mut self, n: usize) { let (gw, gh) = self.gdim(); while self.items.len() > n { let i = self.items.pop().expect("len checked"); if i.solid { mark_rect(&mut self.fl[i.fl].grid, gw, gh, i.r.grow(CLEAR), -1) } } }
    /// Is [t0, t1] along side q of cell c an unbroken stretch of wall that a piece of height h may stand against?
    fn wall_ok(&self, f: usize, r: usize, c: (i32, i32), q: u8, t0: f32, t1: f32, h: f32) -> Option<bool> {
        let fl = &self.fl[f]; let t = tv(q); let (dx, dz) = (t.x as i32, t.y as i32); let win = windows(self.style(fl.s)); let mut seen = false; let (k0, k1) = (((t0 + 2.5) / 5.0).floor() as i32, ((t1 + 2.5) / 5.0 - 1e-4).floor() as i32);
        for k in k0..=k1 { let (x, z) = (c.0 + dx * k, c.1 + dz * k); if !self.inside(x, z) || fl.room[self.at(x, z)] != r as i16 { return None } let e = fl.edge[self.at(x, z)][q as usize]; if !wallish(e) { return None } let m = k as f32 * 5.0;
            if let E::Win | E::Win2 = e { let (hw, sill) = win[(e == E::Win2) as usize]; if t0 < m + hw + 0.08 && t1 > m - hw - 0.08 { seen = true; if h > sill + 0.3 { return None } } }
            for (sgn, over) in [(1i32, t1 > m + 2.5 - 0.02), (-1, t0 < m - 2.5 + 0.02)] { if over && k != if sgn > 0 { k1 } else { k0 } { let (x2, z2) = (x + dx * sgn, z + dz * sgn); if !self.inside(x2, z2) || fl.room[self.at(x2, z2)] != r as i16 { return None } } } } Some(seen) }
    fn spots(&self, f: usize, r: usize, w: f32, h: f32) -> Vec<Ws> { let mut o = vec![]; let fl = &self.fl[f]; let n = (4.6 / 0.3) as i32;
        for &c in &fl.rooms[r].cells { for q in 0..4u8 { if !wallish(fl.edge[self.at(c.0, c.1)][q as usize]) { continue } for k in 0..=n { let t = -2.3 + k as f32 * (4.6 / n as f32); 
            // snap pieces that nearly touch a perpendicular wall into the corner
            let end = |s: i32| { let v = tv(q); let (x, z) = (c.0 + v.x as i32 * s, c.1 + v.y as i32 * s); !self.inside(x, z) || fl.room[self.at(x, z)] != r as i16 || fl.edge[self.at(c.0, c.1)][side_of(v * s as f32)] != E::Open }; let (e0, e1) = (end(-1), end(1)); let lim = 2.5 - 0.2 - w * 0.5; let t = if e1 && t > lim { if t > lim + 0.3 { continue } lim } else if e0 && t < -lim { if t < -lim - 0.3 { continue } -lim } else { t };
            let Some(win) = self.wall_ok(f, r, c, q, t - w * 0.5, t + w * 0.5, h) else { continue }; let d1 = if e1 { 2.5 - t } else { 7.5 - t }; let d0 = if e0 { t + 2.5 } else { t + 7.5 }; o.push(Ws { c, q, t, end: d0.min(d1) - w * 0.5, win }) } } } o }
    /// Position and quarter turn for `name` standing with its back to a wall spot (`t` = its middle).
    fn stand(&self, f: usize, c: (i32, i32), q: u8, t: f32, name: &str) -> (Vec2, u8) { let (lo, hi) = self.dims.of(name); let e = self.fl[f].edge[self.at(c.0, c.1)][q as usize]; let ins = self.inset(c.0, c.1, q, e) + 0.01; let line = self.cell_mid(c.0, c.1) + nv(q) * 2.5; (line + tv(q) * (t + (lo.x + hi.x) * 0.5) - nv(q) * (ins + hi.z), (q + 2) % 4) }
    fn rank(&mut self, v: Vec<Ws>, noise: f32, score: impl Fn(&Ws, Vec2) -> f32) -> Vec<Ws> { let mut k: Vec<(f32, Ws)> = v.into_iter().map(|s| { let p = self.cell_mid(s.c.0, s.c.1) + nv(s.q) * 2.2 + tv(s.q) * s.t; (score(&s, p) + self.rng.range(0.0, noise), s) }).collect(); k.sort_by(|a, b| b.0.total_cmp(&a.0)); k.into_iter().map(|x| x.1).collect() }
    /// Best wall spot for a single piece.
    fn against(&mut self, f: usize, r: usize, name: &'static str, o: Opt, score: impl Fn(&Ws, Vec2) -> f32) -> Option<usize> { let (lo, hi) = self.dims.of(name); let v = self.spots(f, r, hi.x - lo.x, hi.y - lo.y); let v = self.rank(v, 1.0, score); for s in v.iter().take(40) { let (p, q) = self.stand(f, s.c, s.q, s.t, name); if let Some(i) = self.put(f, r, name, p, q, 0.0, o) { return Some(i) } } None }
    /// Pieces side by side along one wall.
    fn row(&mut self, f: usize, r: usize, names: &[&'static str], tint: [u8; 3], score: impl Fn(&Ws, Vec2) -> f32) -> bool {
        let ws: Vec<f32> = names.iter().map(|n| { let (lo, hi) = self.dims.of(n); hi.x - lo.x + 0.03 }).collect(); let tot: f32 = ws.iter().sum(); let v = self.spots(f, r, tot, 0.9); let v = self.rank(v, 1.2, score); let mark = self.items.len();
        for s in v.iter().take(24) { let mut t = s.t - tot * 0.5; let mut ok = true; for (n, w) in names.iter().zip(&ws) { let h = self.dims.of(n).1.y; let (p, q) = self.stand(f, s.c, s.q, t + w * 0.5, n); if self.wall_ok(f, r, s.c, s.q, t, t + w, h).is_none() || self.put(f, r, n, p, q, 0.0, Opt { gap: 0.0, tint, ..O }).is_none() { ok = false; break } t += w } if ok { return true } self.undo(mark) } false }
    /// Open positions of the room on a half-metre lattice, best first (far from walls and other pieces).
    fn centres(&mut self, f: usize, r: usize) -> Vec<Vec2> { let cells = self.fl[f].rooms[r].cells.clone(); let mut v: Vec<(f32, Vec2)> = vec![]; let stand: Vec<Vec2> = self.items.iter().filter(|q| q.fl == f && q.solid).map(|q| q.r.mid()).collect(); for c in cells { let m = self.cell_mid(c.0, c.1); for i in -3..=3 { for j in -3..=3 { let p = m + vec2(i as f32, j as f32) * 0.5; let near = stand.iter().map(|q| (*q - p).length_squared()).fold(16.0f32, f32::min).sqrt(); let key = self.fl[f].keep.iter().map(|k| (p - p.clamp(k.lo, k.hi)).length()).fold(2.0f32, f32::min); v.push((near + key - (i * i + j * j) as f32 * 0.04 + self.rng.range(0.0, 1.0), p)) } } } v.sort_by(|a, b| b.0.total_cmp(&a.0)); v.into_iter().map(|x| x.1).collect() }

    // ------------------------------------------------------------ furniture groups
    fn table_set(&mut self, f: usize, r: usize, chairs: usize) -> bool { let (lo, hi) = self.dims.of("clutter/table"); let (cl, ch) = self.dims.of("clutter/chair"); let mark = self.items.len();
        for p in self.centres(f, r).into_iter().take(16) { let q = self.rng.below(2) as u8; if self.put(f, r, "clutter/table", p, q, 0.0, Opt { gap: 0.25, ..O }).is_none() { continue } let (x, z) = (tv(q), -nv(q)); let dz = (hi.z - lo.z) * 0.5 + (ch.z - cl.z) * 0.5 + 0.06; let dx = (hi.x - lo.x) * 0.5 + (ch.z - cl.z) * 0.5 + 0.06; let sx = if chairs > 2 { 0.38 } else { 0.0 };
            let all = [(vec2(-sx, dz), 0u8), (vec2(sx, -dz), 2), (vec2(sx, dz), 0), (vec2(-sx, -dz), 2), (vec2(dx, 0.0), 1), (vec2(-dx, 0.0), 3)]; let list: Vec<_> = if chairs > 2 { all[..chairs.min(6)].to_vec() } else { all[..2].to_vec() }; let mut n = 0; for (o, dq) in list { let jit = self.rng.range(-0.14, 0.14); if self.put(f, r, "clutter/chair", p + x * o.x + z * o.y, q + dq, jit, Opt { gap: 0.0, ..O }).is_some() { n += 1 } } if n * 2 >= chairs.min(4) && n > 0 { return true } self.undo(mark) } false }
    /// Desk with its chair, against a wall or free-standing.
    fn desk_set(&mut self, f: usize, r: usize, free: bool) -> bool { let (lo, _) = self.dims.of("clutter/desk"); let (cl, ch) = self.dims.of("clutter/chair"); let mark = self.items.len(); let k = -lo.z + (ch.z - cl.z) * 0.5 + 0.12;
        if free { for p in self.centres(f, r).into_iter().take(14) { let q = self.rng.below(4) as u8; if self.put(f, r, "clutter/desk", p, q, 0.0, Opt { gap: 0.2, ..O }).is_some() { let j = self.rng.range(-0.3, 0.3); if self.put(f, r, "clutter/chair", p + nv(q) * k, q + 2, j, Opt { gap: 0.0, ..O }).is_some() { return true } self.undo(mark) } } }
        if let Some(i) = self.against(f, r, "clutter/desk", O, |s, _| 0.5 * s.win as u8 as f32 - 0.1 * s.end) { let (p, q) = (self.items[i].p, (self.items[i].yaw / FRAC_PI_2).round() as u8 % 4); let j = self.rng.range(-0.3, 0.3); if self.put(f, r, "clutter/chair", p + nv(q) * k, q + 2, j, Opt { gap: 0.0, ..O }).is_some() { return true } self.undo(mark) } false }
    /// TV against a wall, sofa facing it across a rug, armchair at the side.
    fn tv_group(&mut self, f: usize, r: usize) -> bool { let mark = self.items.len(); let (lo, hi) = self.dims.of("clutter/tv_stand"); let v = self.spots(f, r, hi.x - lo.x, hi.y - lo.y); let v = self.rank(v, 0.8, |s, _| s.end.min(1.7) - s.win as u8 as f32); let (c0, c1, c2) = (self.cloth[0], self.cloth[1], self.cloth[2]);
        for s in v.iter().take(18) { let (p, q) = self.stand(f, s.c, s.q, s.t, "clutter/tv_stand"); if self.put(f, r, "clutter/tv_stand", p, q, 0.0, O).is_none() { continue } let inn = -nv(s.q);
            for dist in [2.9f32, 2.6, 3.3, 3.8] { let at = p + inn * dist; if self.put(f, r, "clutter/sofa", at, s.q, 0.0, Opt { tint: c0, ..O }).is_none() { continue } let mid = p + inn * (dist * 0.5 + 0.1); self.put(f, r, "clutter/rug", mid, s.q, 0.0, Opt { tint: c2, solid: false, ..O }); let sd = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
                for sd in [sd, -sd] { let j = self.rng.range(0.1, 0.35) * sd; if self.put(f, r, "clutter/armchair", mid + tv(s.q) * 1.85 * sd + inn * 0.3, if sd > 0.0 { s.q + 1 } else { s.q + 3 }, j, Opt { tint: c1, ..O }).is_some() { break } } return true } self.undo(mark) }
        // too tight for the full set
        let ok = self.against(f, r, "clutter/sofa", Opt { tint: c0, ..O }, |s, _| s.end.min(1.5)).is_some(); if ok { let i = self.items.len() - 1; let (p, q) = (self.items[i].p, (self.items[i].yaw / FRAC_PI_2).round() as u8 % 4); self.put(f, r, "clutter/rug", p + nv(q) * 1.3, q, 0.0, Opt { tint: c2, solid: false, ..O }); } ok }
    fn bed_group(&mut self, f: usize, r: usize) { let tint = *self.rng.pick(&self.cloth.clone()); let rug = self.cloth[2]; let keep: Vec<Vec2> = self.fl[f].rooms[r].must.clone(); if let Some(i) = self.against(f, r, "clutter/bed", Opt { tint, ..O }, |s, p| keep.iter().map(|k| k.distance(p)).fold(4.0f32, f32::min) * 0.5 - s.win as u8 as f32 * 0.4 + if s.end < 1.3 { 0.3 } else { 0.0 }) { let (p, q) = (self.items[i].p, (self.items[i].yaw / FRAC_PI_2).round() as u8 % 4);
            if self.rng.chance(0.75) { self.put(f, r, "clutter/rug", p + nv(q) * 1.35, q, 0.0, Opt { tint: rug, solid: false, ..O }); } let (lo, hi) = self.dims.of("clutter/bed"); let (l0, l1) = self.dims.of("clutter/floor_lamp"); let side = (hi.x - lo.x + l1.x - l0.x) * 0.5 + 0.12; let s = if self.rng.chance(0.5) { 1.0 } else { -1.0 }; for s in [s, -s] { if self.put(f, r, "clutter/floor_lamp", p + tv(q) * side * s - nv(q) * (hi.z - 0.35), q, 0.0, O).is_some() { break } } } }
    fn kitchen_run(&mut self, f: usize, r: usize) -> bool { use std::cmp::Ordering; let _ = Ordering::Less; let (fr, co, st, si) = ("clutter/fridge", "clutter/counter", "clutter/stove", "clutter/sink"); let mut sets: Vec<Vec<&'static str>> = vec![vec![fr, co, st, co], vec![fr, co, si, st], vec![fr, st, co], vec![co, st], vec![co]]; if self.rng.chance(0.5) { for s in &mut sets { s.reverse() } } if self.rng.chance(0.4) { sets.swap(0, 1) }
        for s in &sets { if self.row(f, r, s, WHITE, |w, _| 1.0 - w.end * 0.6 + w.win as u8 as f32 * 0.3) { return true } } false }
    /// Several pieces of one kind huddled in a corner.
    fn cluster(&mut self, f: usize, r: usize, name: &'static str, n: usize, tint: [u8; 3]) { let o = Opt { tint, ..O }; let Some(i) = self.against(f, r, name, o, |s, _| -s.end * 0.8) else { return }; let (p0, r0) = (self.items[i].p, self.items[i].r); let step = r0.hi - r0.lo + 0.08; let mut k = 1; for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] { if k >= n { break } let (j, q) = (self.rng.range(-0.1, 0.1), self.rng.below(2) as u8 * 2); let wob = self.rng.range(0.02, 0.08); if self.put(f, r, name, p0 + vec2(dx as f32, dz as f32) * (step + wob), q + (self.items[i].yaw / FRAC_PI_2).round() as u8, j * 0.4, Opt { gap: 0.0, tint, ..O }).is_some() { k += 1 } } }
    fn lamp(&mut self, f: usize, r: usize) { self.against(f, r, "clutter/floor_lamp", O, |s, _| -s.end); }

    fn furniture(&mut self) { if self.b.bare { return } for f in 0..self.fl.len() { for r in 0..self.fl[f].rooms.len() { self.furnish(f, r) } } }
    fn furnish(&mut self, f: usize, r: usize) {
        use Room::*; let (kind, n) = (self.fl[f].rooms[r].kind, self.fl[f].rooms[r].cells.len()); let cloth = self.cloth; let plain = |s: &Ws, _: Vec2| -s.end * 0.3 - s.win as u8 as f32; let c = |g: &mut Rng, p: f32| g.chance(p);
        match kind {
            Living => { self.tv_group(f, r); self.against(f, r, "clutter/bookshelf", O, plain); if n > 1 { self.table_set(f, r, 4); self.against(f, r, "clutter/cabinet", O, plain); } self.lamp(f, r); if n > 2 { self.against(f, r, "clutter/bookshelf", O, plain); } }
            Kitchen => { let had = self.items.len(); self.kitchen_run(f, r); if !self.items[had..].iter().any(|i| i.name == "clutter/stove") { for a in ["clutter/stove", "clutter/fridge", "clutter/sink", "clutter/counter"] { if !self.items[had..].iter().any(|i| i.name == a) { self.against(f, r, a, O, |s, _| -s.end * 0.5 - s.win as u8 as f32 * 0.2); } } } let k = if n > 1 { 6 } else if c(&mut self.rng, 0.6) { 4 } else { 2 }; self.table_set(f, r, k); if c(&mut self.rng, 0.6) { self.against(f, r, "clutter/cabinet", O, plain); } if n > 1 { self.row(f, r, &["clutter/counter", "clutter/counter"], WHITE, |s, _| -s.end); } }
            Bed => { for _ in 0..if n > 4 { 3 } else { n.min(2) } { self.bed_group(f, r) } if n > 4 { self.tv_group(f, r); self.lamp(f, r) } self.against(f, r, "clutter/cabinet", O, plain); if c(&mut self.rng, 0.55) { self.desk_set(f, r, false); } else { let i = self.rng.below(2); self.against(f, r, ["clutter/bookshelf", "clutter/armchair"][i], Opt { tint: if i == 1 { cloth[1] } else { WHITE }, ..O }, plain); } if n > 1 { self.against(f, r, "clutter/bookshelf", O, plain); } }
            Bath => { self.against(f, r, "clutter/bathtub", O, |s, _| -s.end * 0.8); self.against(f, r, "clutter/sink", O, |s, _| s.end.min(1.0) * 0.4 - s.win as u8 as f32); self.against(f, r, "clutter/toilet", O, |s, _| -s.end * 0.3); if c(&mut self.rng, 0.6) { self.against(f, r, "clutter/cabinet", O, plain); } }
            Hall => { let k = self.rng.below(3); self.against(f, r, ["clutter/bookshelf", "clutter/cabinet", "clutter/bench"][k], O, plain); if c(&mut self.rng, 0.6) { self.against(f, r, "clutter/armchair", Opt { tint: cloth[1], ..O }, plain); self.lamp(f, r) } if n > 3 { self.table_set(f, r, 2); self.against(f, r, "clutter/bench", O, |s, _| s.win as u8 as f32); self.against(f, r, "clutter/bookshelf", O, plain); self.against(f, r, "clutter/planter", O, |s, _| -s.end * 0.5); } else if self.b.usage == Use::House && f == 0 { self.against(f, r, "clutter/bench", O, |s, _| s.win as u8 as f32); } }
            Shop => { let front = self.cell_mid(self.front, 0); self.till(f, r, front, "clutter/counter"); self.gondolas(f, r); let w = 1 + n / 3; for _ in 0..w { self.against(f, r, "clutter/shelf_store", O, |s, p| p.distance(front) * 0.12 - s.win as u8 as f32); } let k = 1 + self.rng.below(2); if !self.row(f, r, &["clutter/fridge", "clutter/fridge", "clutter/fridge"][..k + 1], WHITE, |s, _| -s.end * 0.5) { self.against(f, r, "clutter/fridge", O, plain); } if n < 4 { self.row(f, r, &["clutter/counter", "clutter/counter"], WHITE, |s, _| s.win as u8 as f32); self.against(f, r, "clutter/crate_wood", O, |s, _| -s.end * 0.5); self.cluster(f, r, "clutter/barrel", 2, WHITE); } }
            Storage => { self.against(f, r, "clutter/shelf_store", O, plain); if c(&mut self.rng, 0.7) { self.against(f, r, "clutter/crate_stack", O, plain); } let k = 1 + self.rng.below(3); self.cluster(f, r, "clutter/barrel", k, WHITE); self.pallet(f, r); if n > 1 { self.against(f, r, "clutter/shelf_store", O, plain); self.against(f, r, "clutter/crate_wood", O, plain); } if c(&mut self.rng, 0.3) { self.desk_set(f, r, false); } }
            Office => { for _ in 0..n.min(4) + (n == 1) as usize { let fr = n > 1 && c(&mut self.rng, 0.75); self.desk_set(f, r, fr); } self.against(f, r, "clutter/cabinet", O, plain); self.against(f, r, "clutter/bookshelf", O, plain); if n > 2 { self.table_set(f, r, 6); self.against(f, r, "clutter/cabinet", O, plain); } if c(&mut self.rng, 0.5) { self.against(f, r, "clutter/planter", O, |s, _| -s.end); } }
            Work => { self.vehicle(f, r); self.row(f, r, &["clutter/desk", "clutter/cabinet"], WHITE, |s, _| -s.end * 0.4); self.against(f, r, "clutter/shelf_store", O, plain); let k = 2 + self.rng.below(3); self.cluster(f, r, "clutter/barrel", k, WHITE); if n > 1 { self.against(f, r, "clutter/crate_stack", O, plain); self.pallet(f, r); self.row(f, r, &["clutter/counter", "clutter/counter"], WHITE, plain); } if n > 4 { self.against(f, r, "clutter/shelf_store", O, plain); } }
            Lab => { for _ in 0..n.div_ceil(2) { self.island(f, r) } self.row(f, r, &["clutter/counter", "clutter/sink", "clutter/counter"], WHITE, plain); self.against(f, r, "clutter/cabinet", O, plain); self.against(f, r, "clutter/fridge", O, plain); self.desk_set(f, r, false); if n > 2 { self.against(f, r, "clutter/shelf_store", O, plain); self.against(f, r, "clutter/cabinet", O, plain); } }
            Lounge => { if self.b.usage == Use::Inn && self.fl[f].rooms.iter().take(r).all(|q| q.kind != Lounge) || n > 2 { self.bar(f, r) } else { self.tv_group(f, r); } let k = (n * 2).div_ceil(3).max(1); for _ in 0..k { let q = if c(&mut self.rng, 0.6) { 4 } else { 2 }; self.table_set(f, r, q); } self.against(f, r, "clutter/bookshelf", O, plain); self.against(f, r, "clutter/bench", O, |s, _| s.win as u8 as f32); self.lamp(f, r) }
            Barn => { if n >= 6 && f == 0 { self.against(f, r, "clutter/tractor", Opt { tint: [178, 82, 68], ..O }, |s, _| -s.end * 0.2); } self.stalls(f, r); for _ in 0..1 + n / 4 { self.bales(f, r) } let k = 1 + n / 5; for _ in 0..k { self.against(f, r, "clutter/hay_round", O, plain); } let k = 1 + self.rng.below(3); self.cluster(f, r, "clutter/barrel", k, WHITE); self.against(f, r, "clutter/crate_stack", O, plain); self.pallet(f, r); for i in 0..n / 4 { self.loose(f, r, ["clutter/hay_round", "clutter/crate_stack", "clutter/hay_round", "clutter/crate_wood"][i % 4], 0.9); } }
            Depot => { if n >= 8 && f == 0 { const BOX: [[u8; 3]; 4] = [[43, 154, 152], [216, 160, 56], [124, 74, 107], [233, 221, 195]]; for _ in 0..n / 8 { let t = BOX[self.rng.below(4)]; self.big_box(f, r, t) } } self.gondolas(f, r); for _ in 0..1 + n / 5 { self.pallet(f, r); self.against(f, r, "clutter/crate_stack", O, plain); } let k = 2 + self.rng.below(3); self.cluster(f, r, "clutter/barrel", k, WHITE); for _ in 0..1 + n / 6 { self.against(f, r, "clutter/shelf_store", O, plain); } self.desk_set(f, r, false); }
            Cabin => { if self.fl[f].rooms.iter().all(|q| q.kind != Bed) && self.top() == 0 { self.bed_group(f, r) } else { self.tv_group(f, r); } self.kitchen_run(f, r); if n > 1 && self.top() == 0 { self.tv_or_hearth(f, r); } let k = if n > 1 { 4 } else { 2 }; self.table_set(f, r, k); self.against(f, r, "clutter/bookshelf", O, plain); if n > 2 { self.against(f, r, "clutter/cabinet", O, plain); self.lamp(f, r) } }
            Roof => { let (a, nn): (&'static str, usize) = match self.b.usage { Use::Lab | Use::Office => ("clutter/solar_panel", 1 + n / 5), Use::Shop | Use::Inn | Use::House => ("clutter/planter", 1 + n / 5), _ => ("clutter/crate_wood", 1 + n / 6) }; for _ in 0..nn { self.against(f, r, a, O, |s, _| s.end.min(1.5) * 0.4); } if self.b.usage == Use::Lab || self.b.usage == Use::Office { self.loose(f, r, "clutter/antenna_dish", 0.6); } self.against(f, r, "clutter/crate_stack", O, |s, _| -s.end * 0.4); if c(&mut self.rng, 0.5) && n > 3 { self.table_set(f, r, 4); } }
            Ruin => {} } }
    /// Free-standing single piece somewhere in the open.
    fn loose(&mut self, f: usize, r: usize, name: &'static str, gap: f32) -> bool { for p in self.centres(f, r).into_iter().take(14) { let q = self.rng.below(4) as u8; if self.put(f, r, name, p, q, 0.0, Opt { gap, ..O }).is_some() { return true } } false }
    fn tv_or_hearth(&mut self, f: usize, r: usize) { if self.rng.chance(0.5) { self.tv_group(f, r); } else { let t = Opt { tint: self.cloth[0], ..O }; if let Some(i) = self.against(f, r, "clutter/sofa", t, |s, _| s.end.min(1.2)) { let (p, q) = (self.items[i].p, (self.items[i].yaw / FRAC_PI_2).round() as u8 % 4); let u = Opt { tint: self.cloth[2], solid: false, ..O }; self.put(f, r, "clutter/rug", p + nv(q) * 1.4, q, 0.0, u); } } }
    fn pallet(&mut self, f: usize, r: usize) { if let Some(i) = self.against(f, r, "clutter/pallet", O, |s, _| -(s.end - 0.6).abs() * 0.4) { if self.rng.chance(0.75) { let (p, y) = (self.items[i].p, self.dims.of("clutter/pallet").1.y); let q = (self.items[i].yaw / FRAC_PI_2).round() as u8; self.put(f, r, "clutter/crate_wood", p, q, 0.0, Opt { y, ..O }); } } }
    fn till(&mut self, f: usize, r: usize, front: Vec2, what: &'static str) { let (lo, hi) = self.dims.of(what); let w = hi.x - lo.x + 0.02; let mark = self.items.len(); let sd = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        for sd in [sd, -sd] { for (ox, oz) in [(3.4f32, 2.6f32), (2.6, 3.0), (3.4, 1.9), (1.9, 3.6)] { for q in [1u8, 0] { let p = vec2(front.x + ox * sd, oz); let q = if q == 1 && sd > 0.0 { 1 } else if q == 1 { 3 } else { 0 }; let ax = tv(q); let a = self.put(f, r, what, p, q, 0.0, Opt { gap: 0.1, ..O }).is_some(); if a { self.put(f, r, what, p + ax * w, q, 0.0, Opt { gap: 0.0, ..O }); return } } } }
        self.undo(mark); self.row(f, r, &[what, what], WHITE, |s, p| -s.end * 0.1 - p.distance(front) * 0.2); }
    /// Shelf aisles running away from the door.
    fn gondolas(&mut self, f: usize, r: usize) { let cells = self.fl[f].rooms[r].cells.clone(); let (x0, x1, z0, z1) = cells.iter().fold((99, -1, 99, -1), |a, c| (a.0.min(c.0), a.1.max(c.0), a.2.min(c.1), a.3.max(c.1))); let (lo, hi) = self.dims.of("clutter/shelf_store"); let (len, dep) = (hi.x - lo.x, hi.z - lo.z); let deep = self.rng.chance(0.7); let pitch = dep + 1.75; let (a0, a1, b0, b1) = if deep { (x0, x1, z0, z1) } else { (z0, z1, x0, x1) };
        let (a0, a1, b0, b1) = (a0 as f32 * 5.0 + 1.5, a1 as f32 * 5.0 + 3.5, b0 as f32 * 5.0 + 1.6, b1 as f32 * 5.0 + 3.4); let n = ((a1 - a0 - dep) / pitch).floor().max(0.0) as i32; let off = ((a1 - a0) - n as f32 * pitch) * 0.5; let skip = self.rng.range(0.1, 0.22);
        for i in 0..=n { let a = a0 + off + i as f32 * pitch; let mut b = b0 + len * 0.5; while b + len * 0.5 <= b1 + 0.1 { let two = b + len * 1.5 <= b1 + 0.1; if !self.rng.chance(skip) { let p = |b: f32| if deep { vec2(a, b) } else { vec2(b, a) }; let q = if deep { 1 } else { 0 }; /* depots stack mostly crates, shops only shelves */ let name = if self.fl[f].rooms[r].kind == Room::Depot && self.rng.chance(0.65) { "clutter/crate_stack" } else { "clutter/shelf_store" }; self.put(f, r, name, p(b), q, 0.0, Opt { gap: 0.02, ..O }); if two { self.put(f, r, name, p(b + len + 0.04), q, 0.0, Opt { gap: 0.02, ..O }); } } b += len * 2.0 + 1.7 } } }
    fn island(&mut self, f: usize, r: usize) { let (lo, hi) = self.dims.of("clutter/counter"); let w = hi.x - lo.x + 0.02; let mark = self.items.len(); for p in self.centres(f, r).into_iter().take(12) { let q = self.rng.below(2) as u8; let (x, z) = (tv(q), -nv(q)); let mut n = 0; for (sx, back) in [(-0.5, false), (0.5, false), (-0.5, true), (0.5, true)] { let at = p + x * w * sx + z * if back { hi.z + 0.02 } else { -hi.z - 0.02 }; if self.put(f, r, "clutter/counter", at, if back { q + 2 } else { q }, 0.0, Opt { gap: 0.0, ..O }).is_some() { n += 1 } } if n == 4 { return } self.undo(mark) } }
    /// Bar: counters in front of a shelf wall with room to stand behind, else counters along a wall.
    fn bar(&mut self, f: usize, r: usize) { let (lo, hi) = self.dims.of("clutter/counter"); let w = hi.x - lo.x + 0.02; let v = self.spots(f, r, w * 2.0, 2.1); let v = self.rank(v, 0.8, |s, _| -s.end * 0.3 - s.win as u8 as f32); let mark = self.items.len(); for s in v.iter().take(14) { let (p, q) = self.stand(f, s.c, s.q, s.t - w * 0.4, "clutter/bookshelf"); if self.put(f, r, "clutter/bookshelf", p, q, 0.0, O).is_none() { continue } let base = self.cell_mid(s.c.0, s.c.1) + nv(s.q) * 2.5 + tv(s.q) * s.t - nv(s.q) * 1.95; let ok = [-0.5, 0.5].iter().all(|k| self.put(f, r, "clutter/counter", base + tv(s.q) * w * *k, q, 0.0, Opt { gap: 0.0, ..O }).is_some()); if ok { let (p, q) = self.stand(f, s.c, s.q, s.t + w * 0.4, "clutter/bookshelf"); self.put(f, r, "clutter/bookshelf", p, q, 0.0, O); return } self.undo(mark) }
        self.row(f, r, &["clutter/counter", "clutter/counter", "clutter/counter"], WHITE, |s, _| -s.end * 0.3); }
    fn vehicle(&mut self, f: usize, r: usize) { if f > 0 || self.d < 2 { return } let name = if self.rng.chance(0.6) { "clutter/car_sedan" } else { "clutter/car_pickup" }; const CAR: [[u8; 3]; 6] = [[214, 84, 62], [63, 122, 168], [236, 226, 206], [226, 168, 62], [92, 138, 98], [180, 196, 200]]; let tint = CAR[self.rng.below(6)]; let len = -self.dims.of(name).0.z; let q = self.rng.below(2) as u8 * 2; for i in 0..self.w { if self.ext[0][0][i as usize] == E::Wide && self.put(f, r, name, vec2(i as f32 * 5.0 + 2.5, 2.05 + len), q, 0.0, Opt { gap: 0.1, tint, ..O }).is_some() { return } } }
    fn big_box(&mut self, f: usize, r: usize, tint: [u8; 3]) { for p in self.centres(f, r).into_iter().take(24) { let q = self.rng.below(2) as u8; if self.put(f, r, "clutter/shipping_container", p, q, 0.0, Opt { gap: 0.9, tint, ..O }).is_some() { return } } }
    /// Stacked straw: a row on the floor, a shorter row on top.
    fn bales(&mut self, f: usize, r: usize) { let (lo, hi) = self.dims.of("clutter/hay_bale"); let (w, h) = (hi.x - lo.x + 0.03, hi.y - 0.07); let mark = self.items.len(); let n = 2 + self.rng.below(2); let row: Vec<&'static str> = vec!["clutter/hay_bale"; n]; if self.row(f, r, &row, WHITE, |s, _| -s.end * 0.6 - s.win as u8 as f32 * 0.4) { let (a, q) = (self.items[mark].p, (self.items[mark].yaw / FRAC_PI_2).round() as u8); let dir = (self.items[mark + 1].p - a).normalize_or(Vec2::X); for k in 0..n - 1 { let j = self.rng.range(-0.06, 0.06); self.put(f, r, "clutter/hay_bale", a + dir * w * (k as f32 + 0.5), q, j, Opt { y: h, ..O }); } } }
    /// Low rails between bays along the long walls.
    fn stalls(&mut self, f: usize, r: usize) { if self.w < 2 || self.d < 2 { return } let cells = self.fl[f].rooms[r].cells.clone(); for c in cells { let i = self.at(c.0, c.1); if c.1 + 1 < self.d && self.fl[f].edge[i][2] == E::Open && (c.0 == 0 || c.0 == self.w - 1) && self.rng.chance(0.8) { let p = self.cell_mid(c.0, c.1) + vec2(if c.0 == 0 { 0.2 } else { -0.2 }, 2.5); self.put(f, r, "clutter/fence_wood", p, 0, 0.0, O); } } }

    // ------------------------------------------------------------ loot
    fn place_loot(&mut self) {
        let round = |g: &mut Rng, x: f32| x.floor() as usize + g.chance(x.fract()) as usize; let k = self.b.loot.max(0.0); let roof = |a: &Self, f: usize| a.fl[f].s >= a.b.storeys && a.fl[f].rooms[0].kind == Room::Roof;
        let cells: usize = (0..self.fl.len()).filter(|f| !roof(self, *f)).map(|f| self.fl[f].room.iter().filter(|r| **r >= 0).count()).sum(); let c = cells as f32;
        let mut chests = round(&mut self.rng, c * CHESTS_PER_CELL * k); if chests == 0 && k > 0.0 && (c >= 3.0 || self.rng.chance(0.5)) { chests = 1 }
        let mut taken: Vec<(usize, usize)> = vec![]; if (0..self.fl.len()).any(|f| roof(self, f)) && self.rng.chance(ROOF_CHEST * k) { let f = self.fl.len() - 1; self.chest(f, 0); }
        for _ in 0..chests { let mut v: Vec<(f32, usize, usize)> = vec![]; for f in 0..self.fl.len() { if roof(self, f) { continue } for r in 0..self.fl[f].rooms.len() { let q = &self.fl[f].rooms[r]; let kw = match q.kind { Room::Storage | Room::Bed | Room::Office => 1.5, Room::Bath | Room::Hall => 0.6, Room::Kitchen => 0.8, _ => 1.0 }; let used = taken.iter().filter(|t| **t == (f, r)).count() as f32; let score = (q.cells.len() as f32).sqrt() * kw * (1.0 + 0.4 * self.fl[f].s as f32) / (1.0 + 2.5 * used) * self.rng.range(0.4, 1.0); v.push((score, f, r)) } } v.sort_by(|a, b| b.0.total_cmp(&a.0)); for (_, f, r) in v { if self.chest(f, r) { taken.push((f, r)); break } } }
        // crowded little buildings: give up the pieces placed last until the promised chest fits
        if chests > 0 && taken.is_empty() { for _ in 0..12 { let Some(n) = self.items.len().checked_sub(1) else { break }; if self.items[n].loot.is_some() { break } let (f, r) = (self.items[n].fl, self.items[n].room); self.undo(n); if self.chest(f, r) { break } } }
        let ammo = round(&mut self.rng, c * AMMO_PER_CELL * k); for _ in 0..ammo { let f = self.rng.below(self.fl.len()); let r = self.rng.below(self.fl[f].rooms.len()); self.against(f, r, "gear/ammo_box", Opt { loot: Some(LootKind::AmmoBox), ..O }, |s, _| -s.end * 0.4); }
        let want = c * FLOOR_LOOT_PER_CELL * k; let mut left = round(&mut self.rng, want); for f in 0..self.fl.len() { let n = self.fl[f].room.iter().filter(|r| **r >= 0).count() as f32; let q = if roof(self, f) { 1 + self.rng.below(2) } else { let share = if f + 1 == self.fl.len() || roof(self, f + 1) { left } else { round(&mut self.rng, n * FLOOR_LOOT_PER_CELL * k).min(left) }; left -= share; share }; self.scatter(f, q) } }
    fn chest(&mut self, f: usize, r: usize) -> bool { let m = self.fl[f].rooms[r].must.clone(); self.against(f, r, "gear/chest_closed", Opt { loot: Some(LootKind::Chest), gap: 0.05, ..O }, |s, p| m.iter().map(|k| k.distance(p)).fold(5.0f32, f32::min) * 0.35 - s.win as u8 as f32 * 0.5 - s.end * 0.1).is_some() }
    /// Floor items: farthest-point sampling over reachable, uncluttered floor.
    fn scatter(&mut self, f: usize, n: usize) { let (gw, gh) = self.gdim(); let ok = reach(&self.fl[f], gw, gh, self.w, None); let c: Vec<Vec2> = (0..ok.len()).filter(|i| ok[*i]).map(|i| gpos(i as i32 % gw, i as i32 / gw)).filter(|p| !self.fl[f].keep.iter().any(|k| k.has(*p))).collect(); if c.is_empty() { return }
        for _ in 0..n { let mut best = (-1.0f32, Vec2::ZERO); for _ in 0..14 { let p = *self.rng.pick(&c); let near = self.floor_loot.iter().filter(|l| l.0 == f).map(|l| l.1.distance(p)).fold(6.0f32, f32::min); if near > best.0 { best = (near, p) } } if best.0 > 1.2 { self.floor_loot.push((f, best.1)) } } }
    fn anchors(&mut self) { let (gw, gh) = self.gdim(); for f in 0..self.fl.len() { let ok = reach(&self.fl[f], gw, gh, self.w, None); for r in 0..self.fl[f].rooms.len() { let m = { let c = &self.fl[f].rooms[r].cells; c.iter().fold(Vec2::ZERO, |a, c| a + self.cell_mid(c.0, c.1)) / c.len().max(1) as f32 }; let best = (0..ok.len()).filter(|i| ok[*i]).map(|i| (i, gpos(i as i32 % gw, i as i32 / gw))).filter(|(_, p)| self.fl[f].room[self.at((p.x / 5.0) as i32, (p.y / 5.0) as i32)] == r as i16).map(|x| x.1).min_by(|a, b| a.distance(m).total_cmp(&b.distance(m))); self.fl[f].rooms[r].anchor = best.unwrap_or(m) } } }

    // ------------------------------------------------------------ ruins
    /// Roofless shell: walls stand near one corner and crumble away from it.
    fn ruin(&mut self) {
        let (b, w, d) = (self.b, self.w, self.d); let corner = (self.rng.below(2) as i32 * w, self.rng.below(2) as i32 * d); let c0 = vec2(corner.0 as f32, corner.1 as f32) * 5.0; let far = (vec2(w as f32, d as f32) * 5.0).length(); let t = self.tint; let mut ground: [Vec<E>; 4] = Default::default(); self.front = (w - 1) / 2;
        for z in 0..d { for x in 0..w { let c = self.cell_mid(x, z); if !b.piles { self.part(0, "foundation", vec3(c.x, -0.05, c.y), 0, WHITE) } self.part(0, "floor", vec3(c.x, 0.0, c.y), 0, WHITE) } }
        let mut stand: HashMap<(i32, i32), i32> = HashMap::new(); let mut below: [Vec<bool>; 4] = Default::default(); let mut whole: Whole = Default::default();
        for s in 0..b.storeys.max(1) { for q in 0..4u8 { for i in 0..side_len(b, q) { let p = panel(b, q, i); let k = p.distance(c0) / far + self.rng.range(-0.12, 0.12) + s as f32 * 0.3; let base = s == 0 || below[q as usize][i as usize]; let door = s == 0 && q == 0 && i == self.front; let free = self.party.wall.get(&edge_key(b, q, i, b.lvl() + s)).is_none(); let full = base && k < 0.5 && free; let half = base && !full && !door && k < 0.78 && free;
            if s == 0 { below[q as usize].push(full); ground[q as usize].push(if !free || full || half { E::Wall } else { E::Open }) } else { below[q as usize][i as usize] = full }
            let y = s as f32 * 4.0; if full { let n = if door { "wall_door" } else { *self.rng.pick(&["wall_window", "wall", "wall_window", "wall_window2"]) }; if door { ground[0][i as usize] = E::Door } whole.insert((q, i, s), (self.parts.len(), door)); self.part(s, n, vec3(p.x, y, p.y), q, t) } else if half { if crate::places::ruins::RUINS_ON { whole.insert((q, i, s), (self.parts.len(), false)); } self.part(s, "wall_half", vec3(p.x, y, p.y), q, t) }
            if full { let v = tv(q); for e in [-2.5f32, 2.5] { let c = p + v * e; let c = ((c.x / 5.0).round() as i32, (c.y / 5.0).round() as i32); if (c.0 == 0 || c.0 == w) && (c.1 == 0 || c.1 == d) { stand.insert(c, s); } } } } } }
        self.broken_tops(&whole);
        for z in [0, d] { for x in [0, w] { if let Some(n) = stand.get(&(x, z)) { for s in 0..=*n { if self.party.post.contains_key(&vert_key(b, x, z, b.lvl() + s)) { continue } self.part(s, "corner", vec3(x as f32 * 5.0, s as f32 * 4.0, z as f32 * 5.0), 0, t) } } } }
        self.ext.push(ground); let nc = (w * d) as usize; let mut fl = Fl { s: 0, room: vec![0; nc], edge: vec![[E::Open; 4]; nc], keep: vec![], rooms: vec![Rm { kind: Room::Ruin, cells: (0..nc as i32).map(|i| (i % w, i / w)).collect(), must: vec![], anchor: Vec2::ZERO }], grid: vec![] };
        // open sides count as low walls for placement, but always leave a clear way in
        for z in 0..d { for x in 0..w { for q in 0..4u8 { let v = DV[q as usize]; if !self.inside(x + v.0, z + v.1) { let e = self.ext[0][q as usize][if q % 2 == 0 { x } else { z } as usize]; fl.edge[(z * w + x) as usize][q as usize] = if e == E::Open { E::Door } else { e } } } } }
        self.fl.push(fl); self.prepare(0); let wall = |s: &Ws, _: Vec2| -s.end * 0.3; for n in ["clutter/crate_stack", "clutter/pallet", "clutter/crate_wood", "nature/rock_s_a", "nature/rock_s_b", "clutter/bench"] { if self.rng.chance(0.65) { self.against(0, 0, n, O, wall); } } self.cluster(0, 0, "clutter/barrel", 2, WHITE); if nc > 3 { self.loose(0, 0, "clutter/crate_wood", 0.3); self.loose(0, 0, "nature/rock_s_b", 0.3); } self.place_loot(); self.anchors() }
    /// The highest whole panel of every stretch of wall is the one that broke. It falls towards a gap; beside a neighbour or a
    /// corner the bite sits in its middle, so no corner post stands alone. What fell lies outside, below the break.
    fn broken_tops(&mut self, whole: &Whole) {
        for (&(q, i, s), &(part, door)) in whole {
            if !crate::places::ruins::RUINS_ON || door || whole.contains_key(&(q, i, s + 1)) || !self.has(s, "wall_ruin_a") { continue }
            let next = i + if q == 0 || q == 3 { 1 } else { -1 };
            let falls = (0..side_len(self.b, q)).contains(&next) && !whole.contains_key(&(q, next, s));
            self.parts[part].name = format!("kit/{}/{}", self.style(s), if falls { "wall_ruin_a" } else { "wall_ruin_b" });
            if self.has(0, "ruin_heap") && !self.b.piles {
                let p = panel(self.b, q, i) + nv(q) * 0.95 + tv(q) * if falls { 1.1 } else { 0.0 };
                self.part(0, "ruin_heap", vec3(p.x, -0.12, p.y), q, self.tint);
            }
        }
    }

    // ------------------------------------------------------------ output
    fn emit(self, out: &mut Out) -> BldInfo {
        let b = self.b; let (o0, l0) = (out.objs.len(), out.loot.len()); let ya = b.yaw(); let mut info = BldInfo { top: self.top(), tenant: if rooms::ROOMS_ON && !b.bare { self.tenant() } else { "" }, ..Default::default() }; let mut base = vec![]; let y_of = |f: usize| self.fl[f].s as f32 * 4.0;
        for (f, fl) in self.fl.iter().enumerate() { base.push(info.rooms.len()); for r in &fl.rooms { info.rooms.push(RoomInfo { storey: fl.s, kind: r.kind, cells: r.cells.iter().map(|c| { let p = b.to_world(c.0 as f32 * 5.0 + 2.5, 0.0, c.1 as f32 * 5.0 + 2.5); (vec2(p.x, p.z) - 2.5, vec2(p.x, p.z) + 2.5) }).collect(), anchor: b.to_world(r.anchor.x, y_of(f), r.anchor.y) }) }
            for z in 0..self.d { for x in 0..self.w { for q in 0..4u8 { let e = fl.edge[self.at(x, z)][q as usize]; let v = DV[q as usize]; let ext = !self.inside(x + v.0, z + v.1); if !matches!(e, E::Door | E::Wide) || fl.room[self.at(x, z)] < 0 || (!ext && q < 2 && fl.s < b.storeys) || (b.usage == Use::Ruin && self.ext[0][q as usize][if q % 2 == 0 { x } else { z } as usize] == E::Open) { continue } let p = self.cell_mid(x, z) + nv(q) * 2.5; let h = p - tv(q) * if e == E::Wide { 1.6 } else { 0.63 }; info.doors.push(DoorInfo { pos: b.to_world(p.x, y_of(f), p.y), yaw: ya + q as f32 * FRAC_PI_2, half: if e == E::Wide { 1.6 } else { 0.65 }, exterior: ext, hinge: b.to_world(h.x, y_of(f), h.y), style: if fl.s < b.storeys { self.style(fl.s) } else { b.style }, finish: self.finish, leaf: None }) } } } }
        for p in &self.parts { let pos = b.to_world(p.p.x, p.p.y, p.p.z); let painted = (self.finish > 0).then(|| format!("{}.{}", p.name, ['a', 'b', 'c', 'd', 'e'][(self.finish as usize).min(4)])).filter(|n| out.reg.get(n).is_some()); let other = b.roof_style.and_then(|st| p.name.strip_prefix("kit/").and_then(|n| n.strip_prefix(st)).and_then(|n| n.strip_prefix('/'))).map(|part| { /* the house finish says nothing about this roof: old reed, or one with a fresh patch */
                let plain = if part.contains("ridge") { "roof_ridge" } else { "roof_slope" }; let patched = format!("{}.b", p.name); if b.seed % 3 == 0 && out.reg.get(&patched).is_some() { patched } else if out.reg.get(&p.name).is_some() { p.name.clone() } else { let k = format!("kit/{}/{plain}", b.roof_style.unwrap_or(b.style)); if out.reg.get(&k).is_some() { k } else { format!("kit/{}/{plain}", b.upper.filter(|_| b.storeys > 1).unwrap_or(b.style)) } } });
            let name = other.as_deref().or(painted.as_deref()).unwrap_or(&p.name);
            if p.door { let i = crate::out::info(name); let n = out.objs.len(); out.put_info(name, pos, Quat::from_rotation_y(ya + p.yaw), 1.0, p.tint, crate::out::Info { harvest: None, solid: false, ..i }); if out.objs.len() > n { if let Some(q) = info.doors.iter_mut().find(|q| q.hinge.distance(pos) < 0.05) { q.leaf = Some(n) } } } else { out.yaw(name, pos, ya + p.yaw, p.tint) } }
        info.annex = self.annex.clone();
        for i in &self.items { let p = b.to_world(i.p.x, y_of(i.fl) + i.y, i.p.y); if let Some(kind) = i.loot { out.loot.push(LootSpot { pos: p, yaw: math::wrap_angle(ya + i.yaw), kind }) } else { let n = out.objs.len(); out.yaw(i.name, p, ya + i.yaw, i.tint); if out.objs.len() > n { info.furniture.push((n, base[i.fl] + i.room)) } } }
        for (f, p) in &self.floor_loot { let y = y_of(*f) + 0.05; out.loot.push(LootSpot { pos: b.to_world(p.x, y, p.y), yaw: math::wrap_angle((p.x * 7.3 + p.y * 3.1) % 6.28), kind: LootKind::Floor }) }
        info.objs = o0..out.objs.len(); info.loot = l0..out.loot.len(); info }
}

fn side_of(v: Vec2) -> usize { if v.y < -0.5 { 0 } else if v.x < -0.5 { 1 } else if v.y > 0.5 { 2 } else { 3 } }
fn gpos(i: i32, j: i32) -> Vec2 { vec2(i as f32 + 0.5, j as f32 + 0.5) * RES }
fn mark_rect(g: &mut [u16], gw: i32, gh: i32, r: R, k: i32) { let q = |v: f32| (v / RES - 0.5).ceil() as i32; for j in q(r.lo.y).max(0)..q(r.hi.y).min(gh) { for i in q(r.lo.x).max(0)..q(r.hi.x).min(gw) { let c = &mut g[(j * gw + i) as usize]; *c = (*c as i32 + k).max(0) as u16 } } }
fn room_at(fl: &Fl, gw: i32, w: i32, i: usize) -> i16 { let _ = w; let (x, z) = (i as i32 % gw / 20, i as i32 / gw / 20); fl.room[(z * (gw / 20) + x) as usize] }
/// Nearest free grid point of room r within half a metre.
fn snap(fl: &Fl, gw: i32, gh: i32, w: i32, r: usize, p: Vec2) -> Option<Vec2> { let c = (p / RES).floor(); let (ci, cj) = (c.x as i32, c.y as i32); let mut best: Option<(f32, Vec2)> = None; for j in (cj - 2).max(0)..=(cj + 2).min(gh - 1) { for i in (ci - 2).max(0)..=(ci + 2).min(gw - 1) { let k = (j * gw + i) as usize; if fl.grid[k] != 0 || room_at(fl, gw, w, k) != r as i16 { continue } let q = gpos(i, j); let d = q.distance(p); if best.is_none_or(|b| d < b.0) { best = Some((d, q)) } } } best.map(|b| b.1) }
/// Free grid cells connected to the level's entrances (or to the first exit of one room, staying inside it).
fn reach(fl: &Fl, gw: i32, gh: i32, w: i32, room: Option<usize>) -> Vec<bool> { let mut seen = vec![false; fl.grid.len()]; let start = match room { Some(r) => fl.rooms[r].must.first().copied(), None => fl.rooms.iter().find_map(|r| r.must.first().copied()) }; let Some(p) = start else { return seen }; let k = ((p.y / RES) as i32 * gw + (p.x / RES) as i32) as usize; let mut st = vec![k]; seen[k] = true;
    while let Some(k) = st.pop() { let (i, j) = (k as i32 % gw, k as i32 / gw); for v in DV { let (x, y) = (i + v.0, j + v.1); if x < 0 || y < 0 || x >= gw || y >= gh { continue } let n = (y * gw + x) as usize; if seen[n] || fl.grid[n] != 0 { continue } let r = room_at(fl, gw, w, n); if r < 0 || room.is_some_and(|q| q as i16 != r) { continue } seen[n] = true; st.push(n) } } seen }
fn connected(fl: &Fl, gw: i32, gh: i32, w: i32, r: usize) -> bool {
    let m = &fl.rooms[r].must; let goals: Vec<usize> = m.iter().map(|p| ((p.y / RES) as i32 * gw + (p.x / RES) as i32) as usize).collect(); let Some(&a) = goals.first() else { return true }; if goals.iter().any(|k| fl.grid[*k] != 0) { return false }
    walk(gw, gh, a, &goals, |n, x, y| fl.grid[n] == 0 && fl.room[(y / 20 * w + x / 20) as usize] == r as i16).is_none() }
/// Walk the grid from `a` over the cells that are `free(index, x, y)`: None as soon as all `goals` are reached, otherwise (or without goals) every cell seen.
fn walk(gw: i32, gh: i32, a: usize, goals: &[usize], free: impl Fn(usize, i32, i32) -> bool) -> Option<Vec<bool>> {
    let mut left = goals.to_vec(); left.retain(|g| *g != a); if left.is_empty() && !goals.is_empty() { return None }
    let mut seen = vec![false; (gw * gh) as usize]; seen[a] = true; let mut st = vec![(a as i32 % gw, a as i32 / gw)];
    while let Some((i, j)) = st.pop() { for v in DV { let (x, y) = (i + v.0, j + v.1); if x < 0 || y < 0 || x >= gw || y >= gh { continue } let n = (y * gw + x) as usize; if seen[n] || !free(n, x, y) { continue } seen[n] = true; st.push((x, y)); if left.contains(&n) { left.retain(|g| *g != n); if left.is_empty() { return None } } } } Some(seen) }
#[cfg(all(test, feature = "props"))]
mod props_agree { use super::*; #[test] fn lining_tints() { for m in ["bed", "study", "living", "kitchen", "hall", "store"] { for s in 0..40 { let t = pal_props::kit::lining::tint_for(m, s); assert_eq!(lining_tint(m, s), [t[0], t[1], t[2]], "{m} {s}") } } } }
