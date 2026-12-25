//! One function per named place. Local metres around the place's centre: x east, z south. Yaw constants N/W/S/E say where a front looks.
use crate::building::{Bld, Roof, Use};
use crate::plan::*;
use pal_core::*;
pub mod beaches; pub mod bonded;
pub mod coast;
pub mod crane;
pub mod r_high;
pub mod r_lantern;
pub mod r_lantern_walls;
pub mod r_city;
pub mod r_north;
pub mod r_farm;
pub mod r_south;
pub mod r_grove;
pub mod r_plain;
pub mod r_east;
pub mod r_water;
pub mod r_kerf;
pub mod r_quill;
pub mod r_rig;
pub mod inland;
pub mod landmarks; pub mod roadside; pub mod littles;
pub mod ruins;
pub mod sites;
pub mod towns;
pub mod upland;

/// Wall colours for the kit's timber houses (multipliers), roof colours, front accents.
pub const CREAM: u32 = 0xFFF4DA; pub const BLUE: u32 = 0x92BCD8; pub const PEACH: u32 = 0xFFC6A0; pub const MINT: u32 = 0xBCE0C2; pub const STRAW: u32 = 0xF5DC96; pub const ROSE: u32 = 0xF2B4A8;
pub const TEAL: u32 = 0x2B9A98; pub const CORAL: u32 = 0xEE6345; pub const AMBER: u32 = 0xF0A93C; pub const INK: u32 = 0x26345A; /* ink for awnings: on cloth the dark one goes black in the shade */ pub const INK_CLOTH: u32 = 0x3A508A; pub const PLUM: u32 = 0x7C4A6B; pub const MUSTARD: u32 = 0xD8A038;

/// A lot turned so that its street lies toward local -Z.
#[derive(Clone, Copy)]
pub struct Frame { pub c: Vec2, pub q: u8 }
impl Frame { pub fn at(&self, x: f32, z: f32) -> (f32, f32) { let v = Quat::from_rotation_y(self.yaw(0.0)) * vec3(x, 0.0, z); (self.c.x + v.x, self.c.y + v.z) } pub fn yaw(&self, y: f32) -> f32 { y + self.q as f32 * std::f32::consts::FRAC_PI_2 } }

#[derive(Clone, Copy, PartialEq)]
pub enum Fence { Picket, Hedge, Wood, Stone, None }
/// Back-garden scenes; every home gets one so no two neighbours read alike.
#[derive(Clone, Copy, PartialEq)]
pub enum Yard { Picnic, Swings, Veg, Boat, Hoop, Camp, Workshop, Orchard }

/// Eight house designs that differ in outline, not just colour.
pub fn house(i: usize) -> Bld { match i % 8 {
    0 => Bld::new("suburb", Use::House, 3, 2, 2, Roof::Gable).porch(), 1 => Bld::new("suburb", Use::House, 2, 3, 2, Roof::Gable).front_gable(), 2 => Bld::new("suburb", Use::House, 4, 2, 1, Roof::Gable).porch(), 3 => Bld::new("brick", Use::House, 3, 2, 2, Roof::Gable).upper("suburb"),
    4 => Bld::new("suburb", Use::House, 4, 2, 2, Roof::Gable), 5 => Bld::new("suburb", Use::House, 2, 4, 1, Roof::Gable).front_gable(), 6 => Bld::new("brick", Use::House, 2, 3, 2, Roof::Gable).front_gable(), _ => Bld::new("modern", Use::House, 3, 3, 2, Roof::Flat).roof_access() } }

impl Site<'_> {
    /// House with garden: front fence with a gate, driveway and car, letterbox, bin, and a back-garden scene. `front` = metres from house front to the street edge.
    #[allow(clippy::too_many_arguments)]
    pub fn home(&mut self, x: f32, z: f32, face: u8, b: Bld, side: f32, front: f32, back: f32, fence: Fence, yard: Yard) {
        let i = self.bld(x, z, face, b); let (lo, hi) = self.p.blds[i].rect(); let b = self.p.blds[i]; let f = Frame { c: (lo + hi) * 0.5 - self.c, q: face }; let (hw, hd) = (b.w as f32 * 2.5, b.d as f32 * 2.5); let (l, r, n, s) = (-hw - side, hw + side, -hd - front + 0.6, hd + back);
        let (m, len) = match fence { Fence::Picket => ("fence_picket", 2.5), Fence::Hedge => ("hedge", 5.0), Fence::Wood => ("fence_wood", 5.0), Fence::Stone => ("wall_stone", 5.0), Fence::None => ("", 5.0) };
        if fence != Fence::None { self.fence(m, len, f.at(l, n), f.at(r, n), &[(r - l) * 0.5, r - l - 2.6]); self.fence(if fence == Fence::Picket { "fence_wood" } else { m }, 5.0, f.at(l, n), f.at(l, s), &[]); self.fence(if fence == Fence::Picket { "fence_wood" } else { m }, 5.0, f.at(r, n), f.at(r, s), &[]); self.fence(if fence == Fence::Picket { "hedge" } else { m }, 5.0, f.at(l, s), f.at(r, s), &[(r - l) * 0.3]) }
        let mut put = |m: &str, x: f32, z: f32, yaw: f32, t: [u8; 3]| { let p = f.at(x, z); self.put(m, p.0, p.1, f.yaw(yaw), Y::Ground, 1.0, t) }; put("mailbox", 1.9, n - 0.5, 0.0, WHITE); put("trash_can", hw + 0.8, -hd + 1.6, 0.0, WHITE);
        let g = hd + back * 0.5; match yard { Yard::Picnic => { put("picnic_table", -hw * 0.4, g, 0.3, WHITE); put("floor_lamp", -hw * 0.4 + 2.2, g + 1.2, 0.0, WHITE); put("planter", hw * 0.6, g + 1.5, 0.0, WHITE) } Yard::Swings => { put("swing_set", -1.5, g, 0.2, WHITE); put("slide", hw - 0.5, g, 1.4, WHITE) }
            Yard::Veg => { for k in 0..3 { let z = hd + 1.9 + k as f32 * 1.7; if z < s - 1.0 { put("planter", -2.4, z, 0.0, WHITE); put("planter", -0.6, z, 0.0, WHITE); put("nature/bush_b", 1.4 + (k % 2) as f32, z, k as f32, [235, 255, 210]) } } put("barrel", hw - 0.7, hd + 1.0, 0.0, WHITE) } Yard::Boat => { put("pallet", -1.0, g - 1.2, 0.0, WHITE); put("pallet", -1.0, g + 1.2, 0.0, WHITE); let p = f.at(-1.0, g); self.put("boat_small", p.0, p.1, f.yaw(0.1), Y::Up(0.16), 1.0, mesh::rgb(CORAL)) }
            Yard::Hoop => { put("basketball_hoop", 0.0, s - 1.4, 0.0, WHITE); put("bench", -hw + 0.8, g, W, WHITE) } Yard::Camp => { put("tent", -1.4, g, 0.5, WHITE); put("campfire", 2.2, g + 0.5, 0.0, WHITE) } Yard::Workshop => { put("kerf/trestles", -hw + 1.9, hd + 1.2, S, WHITE); /* a writing desk stood here, on the lawn (BASICS 55) */ put("crate_stack", 0.9, hd + 1.1, S, WHITE); put("barrel", 2.6, hd + 0.9, 0.0, WHITE); put("pallet", 0.5, g + 1.2, 0.4, WHITE) }
            Yard::Orchard => { put("nature/oak_b", -hw * 0.5, g + 0.6, 1.0, [255, 246, 214]); put("crate_wood", 1.8, g + 0.4, 0.3, WHITE); put("bench", 0.6, g + 1.6, 0.2, WHITE) } }
        if side >= 4.4 { let p = f.at(r - 2.5, -hd + 0.4); let (a, b) = (f.at(r - 2.5, n - 1.0), f.at(r - 2.5, -hd + 3.0)); self.street(&[a, b], 1.7, Cover::Gravel); let y = f.yaw(if (x + z) as i32 % 2 == 0 { N } else { S }); self.car(p.0, p.1, y) }
    }
    /// Straight run of parked cars, some bays empty.
    pub fn parking(&mut self, x: f32, z: f32, dx: f32, dz: f32, n: i32, yaw: f32) { for i in 0..n { if self.rng.chance(0.62) { self.car(x + dx * i as f32, z + dz * i as f32, yaw) } } }
    /// Containers in rows along z; stack heights from a digit string per row ('0' = gap).
    pub fn containers(&mut self, x: f32, z: f32, rows: &[&str], pitch_z: f32) { const C: [u32; 5] = [TEAL, MUSTARD, PLUM, 0xE9DDC3, CORAL]; for (j, r) in rows.iter().enumerate() { for (i, h) in r.bytes().enumerate() { for k in 0..(h - b'0') as i32 { let (px, pz) = (x + i as f32 * 2.75, z + j as f32 * pitch_z); let c = mesh::rgb(C[self.rng.below(5)]); let y = self.y - 0.1 + 2.61 * k as f32; let flip = if self.rng.chance(0.5) { S } else { N }; let open = k == 0 && self.rng.chance(0.22); if open { let k = if self.rng.chance(0.5) { LootKind::Chest } else { LootKind::Floor }; self.loot(k, px, pz, flip) } self.put(if open { "container_open" } else { "shipping_container" }, px, pz, flip, Y::Abs(y), 1.0, c) } } } }
    /// Hull standing in a timber cradle, keel along `yaw`.
    pub fn hull(&mut self, x: f32, z: f32, yaw: f32, scale: f32, tint: u32) { let d = math::yaw_dir(yaw); for k in [-0.9f32, 0.0, 0.9] { let (px, pz) = (x + d.x * k * scale, z + d.z * k * scale); self.put("pallet", px, pz, yaw, Y::Ground, scale.min(1.4), WHITE); self.put("pallet", px, pz, yaw + W, Y::Up(0.17), scale.min(1.4), WHITE) } self.put("boat_small", x, z, yaw, Y::Up(0.36), scale, mesh::rgb(tint)); let r = math::yaw_right(yaw); for (a, b) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] { let o = r * a * 1.02 * scale + d * b * 1.1 * scale; self.put("dock_post", x + o.x, z + o.z, 0.0, Y::Up(0.35 * scale), 1.0, WHITE) } }
    /// Low cover group: crates, barrels, pallets around a point.
    pub fn stores(&mut self, x: f32, z: f32) { let a = self.rng.f() * 6.28; let v: [(&str, f32, f32); 4] = [("crate_stack", 0.0, 0.0), ("crate_wood", 1.9, 0.4), ("barrel", -1.7, 0.5), ("barrel", -1.5, -0.5)]; let q = Quat::from_rotation_y(a); for (m, px, pz) in v { let o = q * vec3(px, 0.0, pz); self.prop(m, x + o.x, z + o.z, a) } }
}

/// The regions in the order they are laid out. A later pad wins where two overlap; the first named place is also the lobby.
pub const REGIONS: &[(&str, fn(&mut Plan, u64))] = &[("high", r_high::region), ("kerf", r_kerf::region), ("quill", r_quill::region), ("lantern", r_lantern::region), ("city", r_city::region), ("north", r_north::region), ("farm", r_farm::region), ("south", r_south::region), ("grove", r_grove::region), ("plain", r_plain::region), ("east", r_east::region), ("water", r_water::region), ("rig", r_rig::region)];
/// Rebuilt versions that wait beside the old ones, by the same keys. A region enters this list when its file has a `region_new`.
pub const NEW: &[(&str, fn(&mut Plan, u64))] = &[("plain", r_plain::region_new), ("rig", r_rig::region_new), ("high", r_high::region_new), ("city", r_city::region_new), ("north", r_north::region_new), ("farm", r_farm::region_new), ("east", r_east::region_next), ("water", r_water::region_new), ("lantern", r_lantern::region_new), ("kerf", r_kerf::region_new), ("quill", r_quill::region_new), ("grove", r_grove::region_new), ("south", r_south::region_new)];
/// The keys whose new version the game builds. Decided here and nowhere else: never by the match seed, never by the network.
/// Keep the list on one line: `pal_app/scripts/regions_off.py` reads it. "lantern" is for previews only: a stamped release takes it out (`PAL_OFF=lantern`) until docs/ORDERS.md says that its ten questions are answered.
pub const NEW_ON: &[&str] = &["water", "lantern", "kerf", "quill", "east", "farm", "north", "high", "rig", "city", "plain", "grove", "south"];
/// The regions in the order of `REGIONS`, with the new version for every key in `on`. A key without a new version changes nothing and is named in a warning.
pub fn layout(on: &[&str]) -> Vec<(&'static str, fn(&mut Plan, u64))> {
    for k in on.iter().filter(|k| !NEW.iter().any(|n| n.0 == **k)) { eprintln!("pal_world: no new version of region \"{k}\"; the old one stays. New versions exist for: {}", NEW.iter().map(|n| n.0).collect::<Vec<_>>().join(", ")) }
    REGIONS.iter().map(|r| (r.0, NEW.iter().find(|n| n.0 == r.0 && on.contains(&n.0)).map_or(r.1, |n| n.1))).collect() }
/// Physical data of a region's own mesh, asked for by `out::info`.
pub fn info(name: &str) -> Option<crate::out::Info> { let (key, n) = name.split_once('/')?; match key { "high" => r_high::info(n), "kerf" => r_kerf::info(n), "quill" => r_quill::info(n), "lantern" => r_lantern::info(n), "city" => r_city::info(n), "crane" => crane::info(n), "north" => r_north::info(n), "farm" => r_farm::info(n), "south" => r_south::info(n), "grove" => r_grove::info(n), "plain" => r_plain::info(n), "east" => r_east::info(n), "water" => r_water::info(n), "town" => towns::info(n), "rig" => r_rig::info(n), _ => None } }
/// Does this mesh belong to a region's own list?
pub fn regional(name: &str) -> bool { name.split_once('/').is_some_and(|q| REGIONS.iter().any(|r| r.0 == q.0)) }
/// Areas of docs/REGIONS.md (key, x0, x1, z0, z1); where they overlap the first one listed wins.
pub const AREAS: &[(&str, f32, f32, f32, f32)] = &[("rig", -940., -820., 555., 675.), ("city", 0., 340., -170., 170.), ("city", -50., 0., -170., 60.), ("lantern", 380., 720., -200., 60.), ("farm", -480., 0., 360., 950.), ("water", -200., 220., 170., 950.), ("plain", -950., -480., 130., 620.), ("quill", 115., 540., -950., -200.), ("north", -230., 115., -950., -200.), ("kerf", -950., -170., -140., 130.), ("high", -950., -230., -950., -140.), ("south", 220., 950., 230., 900.), ("east", 540., 1000., -600., 330.)];
/// Region a point belongs to; what no area covers goes to the nearest one.
pub fn region_of(p: Vec2) -> &'static str { AREAS.iter().map(|a| ((vec2(a.1, a.3) - p).max(p - vec2(a.2, a.4)).max(Vec2::ZERO).length(), a.0)).fold((f32::MAX, ""), |m, a| if a.0 < m.0 { a } else { m }).1 }
/// The one or two regions heard and felt at a point, strongest first, shares summing to 1: they cross over within 20 m on either side of a border.
pub fn region_weights(p: Vec2) -> [(&'static str, f32); 2] { let mut seen: Vec<(&'static str, f32)> = vec![(region_of(p), 1.0)];
    for ring in 1..=4 { for k in 0..16 { let a = (k as f32 + 0.5 * (ring % 2) as f32) / 16.0 * std::f32::consts::TAU; let r = 20.0 * (ring as f32 / 4.0).sqrt(); let key = region_of(p + Vec2::from_angle(a) * r); match seen.iter_mut().find(|s| s.0 == key) { Some(s) => s.1 += 1.0, None => seen.push((key, 1.0)) } } }
    seen.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0))); let (a, b) = (seen[0], seen.get(1).copied().unwrap_or(("", 0.0))); let sum = a.1 + b.1; [(a.0, a.1 / sum), (b.0, b.1 / sum)] }
