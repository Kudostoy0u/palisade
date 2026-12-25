//! Object emission: name -> mesh id, harvest data, surface, solidity. One table for the whole island.
use pal_core::*;
use std::collections::BTreeMap;

/// Collects world objects; unknown meshes are counted, not fatal.
pub struct Out<'a> { pub reg: &'a MeshRegistry, pub objs: Vec<WorldObject>, pub loot: Vec<LootSpot>, pub missing: BTreeMap<String, u32> }

pub struct Info { pub harvest: Option<Harvest>, pub surface: Surface, pub solid: bool }
fn hv(res: Resource, hp: f32, y: u16) -> Option<Harvest> { Some(Harvest { res, hp, yield_: y }) }

/// Harvest, surface and collision class for a mesh name.
pub fn info(name: &str) -> Info {
    use Resource::*; use Surface as F;
    let i = |harvest, surface, solid| Info { harvest, surface, solid };
    // carpets and what hangs on walls: nothing to run into and nothing to harvest; it goes with the wall
    if name.starts_with("room/rug_") || name.starts_with("room/hang_") || name.starts_with("clutter/wall_") && !name.starts_with("clutter/wall_stone") { return i(None, F::Fabric, false) }
    if name.starts_with("room/") { return i(hv(if name.ends_with("safe") || name.ends_with("engine_stand") || name.ends_with("still") { Metal } else { Wood }, 80.0, 10), if name.ends_with("chair") { F::Fabric } else if name.ends_with("safe") || name.ends_with("engine_stand") || name.ends_with("still") { F::Metal } else { F::Wood }, true) }
    if let Some(k) = name.strip_prefix("kit/") { let (style, part) = k.split_once('/').unwrap_or((k, "wall")); let part = part.split('.').next().unwrap_or(part);
        if part.starts_with("win_") && !part.starts_with("win_boarded") { return i(None, F::Fabric, false) }
        let (res, sf) = match style { "brick" => (Brick, F::Brick), "modern" => (Brick, F::Concrete), "industrial" => (Metal, F::Metal), _ => (Wood, F::Wood) };
        return match part {
            "foundation" => i(None, F::Concrete, true), "corner" | "corner_l" | "pilaster" => i(hv(res, 220.0, 16), sf, true), "wall" | "wall_drapes" | "wall_blind" | "wall_ajar" | "wall_bricked" | "wall_plain" | "wall_window" | "wall_window2" | "wall_door" | "wall_wide" => i(hv(res, 200.0, 26), sf, true), "wall_half" => i(hv(res, 130.0, 14), sf, true), "wall_ruin_a" | "wall_ruin_b" => i(hv(res, 150.0, 18), sf, true), "ruin_heap" => i(hv(res, 90.0, 12), sf, true),
            "inner_wall" | "inner_door" => i(hv(Wood, 140.0, 18), F::Wood, true), "floor" | "floor_stairwell" => i(hv(if style == "modern" || style == "industrial" { res } else { Wood }, 200.0, 24), if style == "industrial" { F::Metal } else if style == "modern" { F::Concrete } else { F::Wood }, true),
            "stairs" => i(hv(if style == "industrial" { Metal } else { Wood }, 200.0, 24), if style == "industrial" { F::Metal } else { F::Wood }, true),
            "roof_flat" | "roof_slope" | "gable_end_l" | "gable_end_r" | "hip_l" | "hip_r" | "gable_l" | "gable_r" => i(hv(res, 180.0, 22), sf, true), "parapet" | "chimney" => i(hv(if part == "chimney" { Brick } else { res }, 160.0, 20), if part == "chimney" { F::Brick } else { sf }, true),
            "roof_ridge" | "ridge_end_l" | "ridge_end_r" | "sign_blank" | "door_panel" | "awning" | "awning_small" | "hood" => i(hv(if style == "industrial" { Metal } else { Wood }, 60.0, 8), if part.starts_with("awning") { F::Fabric } else { F::Wood }, true), "porch" | "leanto" => i(hv(Wood, 160.0, 20), F::Wood, true), "wall_bay" => i(hv(res, 200.0, 26), sf, true), "balcony" | "landing" | "stairs_ext" => i(hv(if style == "suburb" || style == "cabin" || style == "barn" { Wood } else { Metal }, 160.0, 20), if style == "suburb" || style == "cabin" || style == "barn" { F::Wood } else { F::Metal }, true), "dormer" => i(hv(res, 120.0, 14), sf, true), "cooler" | "aerial" | "vent_roof" => i(hv(Metal, 60.0, 8), F::Metal, true), "ceiling_light" | "vent_wall" => i(None, F::Metal, false), p if p.starts_with("downpipe") => i(None, F::Metal, false), p if p.starts_with("lining_") => i(None, sf, false), _ => i(hv(res, 150.0, 18), sf, true) } }
    if let Some(mut regional) = crate::places::info(name) {
        // Freestanding regional meshes share durability classes. Keep authored
        // harvest values, terrain, transit machinery and traversal surfaces intact.
        if !regional.solid || regional.harvest.is_some() { return regional }
        let (hp, amount) = match name {
            "city/arcade" | "city/pavilion" | "city/vault" | "east/hark"
            | "kerf/house" | "kerf/shed_bay" | "kerf/shed_end" | "kerf/shed_face"
            | "north/kiln" | "north/stay_lit" | "north/stay_lit_rooms" | "plain/kite_store"
            | "plain/lookout" | "quill/boat_shed" | "quill/promise_tower" | "rig/crew"
            | "rig/pump" | "south/quay_shed" | "south/box_office" | "south/ship_house"
            | "water/hall_bay" | "water/hall_end" | "water/hall_room" => (450., 60),
            "south/box_vinegar" | "south/box_glass" | "south/box_salt" | "south/box_open"
            | "south/box_tipped" | "south/box_hung" | "south/wagon" | "city/tank"
            | "water/dye_vat_a" | "water/dye_vat_b" | "high/tile_kiln" | "kerf/trailer"
            | "kerf/saw_line" | "kerf/elder" | "rig/crew_kit" | "rig/pump_kit" => (300., 40),
            "city/guard_stone" | "city/hall_window" | "city/fire_stair" | "city/parapet"
            | "farm/wall_post" | "farm/mast_ball" | "farm/mast_cones" | "east/ring_seat"
            | "high/snow_den" | "high/roof_ropes" | "kerf/guard" | "kerf/dust_heap"
            | "lantern/bollard" | "lantern/street_gate" | "north/hearth_stack"
            | "plain/gate_block" | "quill/wire_saw" | "quill/door_8" | "quill/door_9"
            | "rig/dive_gear" | "south/glass_bay" | "south/customs_gate" | "south/inn_name"
            | "south/inn_jug" | "south/quay_stones" => (180., 20),
            _ => return regional,
        };
        let res = match regional.surface {
            F::Metal => Metal,
            F::Brick | F::Concrete | F::Rock | F::Glass | F::Sand | F::Snow => Brick,
            _ => Wood,
        };
        regional.harvest = hv(res, hp, amount);
        return regional
    }
    if name.starts_with("world/dam_") { return i(hv(Brick, 160.0, 20), F::Brick, true) }
    if name.starts_with("world/") { return i(None, F::Dirt, false) }
    if let Some(n) = name.strip_prefix("nature/") { let p = |s: &str| n.starts_with(s);
        return if p("oak") || p("maple") { i(hv(Wood, 280.0, 60), F::Wood, true) } else if p("pine") { i(hv(Wood, 260.0, 55), F::Wood, true) } else if p("birch") || p("palm") || p("poplar") { i(hv(Wood, 210.0, 44), F::Wood, true) } else if p("dead_tree") { i(hv(Wood, 160.0, 36), F::Wood, true) }
            else if p("log") { i(hv(Wood, 140.0, 32), F::Wood, true) } else if p("stump") { i(hv(Wood, 100.0, 22), F::Wood, true) } else if p("rock_s") || p("rubble") { i(hv(Brick, 120.0, 20), F::Rock, true) } else if p("rock_m") || p("rock_snow") { i(hv(Brick, 260.0, 44), F::Rock, true) } else if p("rock_l") { i(hv(Brick, 420.0, 70), F::Rock, true) }
            else if p("cliff") || p("arch") || p("sea_stack") { i(None, F::Rock, true) } else { i(None, F::Foliage, false) } }
    let n = name.rsplit('/').next().unwrap_or(name); let n = n.split('.').next().unwrap_or(n);
    match n {
        "fence_wood" | "fence_picket" => i(hv(Wood, 90.0, 12), F::Wood, true), "fence_chain" => i(hv(Metal, 100.0, 12), F::Metal, true), "hedge" => i(hv(Wood, 80.0, 8), F::Foliage, true), "wall_stone" => i(hv(Brick, 200.0, 26), F::Rock, true),
        "car_sedan" | "car_pickup" => i(hv(Metal, 400.0, 60), F::Metal, true), "van" | "tractor" => i(hv(Metal, 450.0, 70), F::Metal, true), "boat_small" => i(hv(Wood, 220.0, 34), F::Wood, true),
        "bench" | "picnic_table" | "table" | "desk" => i(hv(Wood, 80.0, 14), F::Wood, true), "chair" => i(hv(Wood, 40.0, 6), F::Wood, true), "shelf_store" | "bookshelf" | "cabinet" | "tv_stand" => i(hv(Wood, 90.0, 16), F::Wood, true),
        "sofa" | "armchair" | "bed" => i(hv(Wood, 80.0, 14), F::Fabric, true), "counter" | "market_stall" => i(hv(Wood, 110.0, 18), F::Wood, true), "fridge" | "stove" => i(hv(Metal, 120.0, 20), F::Metal, true), "toilet" | "sink" | "bathtub" => i(hv(Brick, 90.0, 12), F::Concrete, true),
        "lamp_post" | "sign_road" | "floor_lamp" | "mailbox" | "trash_can" => i(hv(Metal, 80.0, 12), F::Metal, true), "gas_pump" => i(None, F::Metal, true), "power_pole" => i(hv(Wood, 220.0, 34), F::Wood, true), "dumpster" => i(hv(Metal, 260.0, 40), F::Metal, true),
        "crate_wood" | "pallet" => i(hv(Wood, 80.0, 14), F::Wood, true), "wheelbarrow" | "wheelbarrow_loaded" | "wheelbarrow_tipped" | "wheelbarrow_leaning" => i(hv(Wood, 70.0, 12), F::Wood, true),
        "bicycle" | "bicycle_lying" => i(hv(Metal, 50.0, 8), F::Metal, true), "scarecrow" | "scarecrow_felt" => i(hv(Wood, 40.0, 8), F::Wood, true), "hand_cart" => i(hv(Wood, 120.0, 20), F::Wood, true), "field_gate" | "field_gate_open" => i(hv(Wood, 100.0, 16), F::Wood, true), "field_gate_wide" | "field_gate_wide_open" => i(hv(Wood, 130.0, 20), F::Wood, true), "stile" => i(hv(Wood, 90.0, 14), F::Wood, true),
        "log_pile" => i(hv(Wood, 200.0, 36), F::Wood, true), "washing_line" | "beehive" | "beehive_skep" => i(hv(Wood, 50.0, 8), F::Wood, true), "finger_post" => i(hv(Wood, 80.0, 12), F::Wood, true), "milk_churns" => i(hv(Metal, 80.0, 14), F::Metal, true),
        "well" => i(hv(Brick, 300.0, 40), F::Rock, true), "trough" => i(hv(Brick, 160.0, 24), F::Rock, true), "milestone" => i(hv(Brick, 120.0, 18), F::Rock, true), "crate_stack" => i(hv(Wood, 180.0, 34), F::Wood, true), "barrel" => i(hv(Metal, 90.0, 14), F::Metal, true), "hay_bale" => i(hv(Wood, 90.0, 14), F::Grass, true), "hay_round" => i(hv(Wood, 200.0, 24), F::Grass, true),
        // cover in open fields: stands through seven rifle hits (28 each)
        "bale_stack" | "bale_rounds" => i(hv(Wood, 240.0, 30), F::Grass, true), "farm_trailer" => i(hv(Wood, 300.0, 44), F::Wood, true), "log_stack" => i(hv(Wood, 320.0, 50), F::Wood, true),
        "stone_heap" => i(hv(Brick, 500.0, 50), F::Rock, true), "root_clamp" => i(hv(Wood, 300.0, 24), F::Dirt, true), "sandbags" => i(hv(Brick, 300.0, 24), F::Sand, true),
        "water_tower" | "windpump" | "radio_mast" | "crane" | "gas_canopy" | "silo" => i(hv(Metal, 900.0, 140), F::Metal, true), "shipping_container" | "container_open" => i(hv(Metal, 700.0, 100), F::Metal, true), "billboard" => i(hv(Wood, 260.0, 40), F::Wood, true),
        "dock" | "dock_inner" | "dock_side" | "dock_end" | "dock_post" | "bridge_segment" => i(None, F::Wood, true), "lighthouse" | "clock_tower" => i(None, F::Brick, true), "fountain" | "statue_surveyor" | "planter" => i(hv(Brick, 240.0, 36), F::Concrete, true), "greenhouse" => i(hv(Metal, 400.0, 60), F::Glass, true),
        "food_truck_cakes" | "food_truck_lemonade" | "food_truck_soup" | "food_truck_corn" | "food_truck_pies" | "food_truck_fish" | "road_roller" => i(hv(Metal, 600.0, 90), F::Metal, true), "guard_hut" => i(hv(Wood, 200.0, 34), F::Wood, true), "boom_up" => i(hv(Metal, 120.0, 18), F::Metal, true), "survey_level" | "survey_staff" | "lamp_string" | "swim_board" => i(hv(Wood, 30.0, 4), F::Wood, true),
        "kite" | "sandal" | "lane_rope" | "swim_ring" | "award_peg" => i(None, F::Fabric, false), "footprints" | "keel_mark" => i(None, F::Sand, false), "dance_floor" | "raft_slide" => i(hv(Wood, 180., 20), F::Wood, true), "pontoon" => i(None, F::Wood, true), "sand_fort" => i(hv(Brick, 120., 12), F::Sand, true), "drift_line" => i(None, F::Sand, false), "oar_goal" => i(hv(Wood, 40.0, 6), F::Wood, true), "bath_hut" => i(hv(Wood, 160.0, 26), F::Wood, true), "buoy" => i(hv(Metal, 80., 8), F::Metal, true),
        "rug" | "towel" => i(None, F::Fabric, false), "bottle" => i(None, F::Glass, false), "tin" => i(None, F::Metal, false), "beach_ball" | "football" | "bucket" | "sand_castle" | "sand_heap" | "spade" => i(None, F::Sand, false), "parasol" | "windbreak" | "beach_net" => i(hv(Wood, 40.0, 6), F::Fabric, true), "campfire" | "traffic_cone" => i(hv(Wood, 30.0, 4), F::Wood, false), "slide" | "swing_set" | "basketball_hoop" | "barrier_road" | "antenna_dish" | "solar_panel" => i(hv(Metal, 160.0, 24), F::Metal, true), "tent" => i(hv(Wood, 90.0, 12), F::Fabric, true),
        _ => i(hv(Wood, 100.0, 14), F::Wood, true) }
}

/// Meshes that exist with several numbers and marks, and how many. Which one stands somewhere follows from the place alone, so every visit and every machine sees the same.
const DRESSES: &[(&str, usize)] = &[("clutter/shipping_container", 8), ("clutter/container_open", 3), ("clutter/crate_stack", 3), ("clutter/wall_stone", 3), ("clutter/car_sedan", 5), ("clutter/car_pickup", 3)];
/// Seed of the choice: one that spreads every group in [`DRESSES`] evenly over a yard (test `numbers_are_mixed`; look for another when a group grows).
const MIX: u32 = 2075;
fn dress(name: &str, pos: Vec3) -> Option<String> { dress_by(name, pos, MIX) }
fn dress_by(name: &str, pos: Vec3, seed: u32) -> Option<String> {
    let n = DRESSES.iter().find(|d| d.0 == name)?.1; let at = |v: f32| (v * 2.0).round() as i32; let k = (pal_core::math::hash2(at(pos.x) + 7 * at(pos.y), at(pos.z), seed) * n as f32) as usize; (k > 0).then(|| format!("{name}.{}", (b'a' + k.min(n - 1) as u8) as char))
}
impl<'a> Out<'a> {
    pub fn new(reg: &'a MeshRegistry) -> Self { Out { reg, objs: Vec::with_capacity(50_000), loot: vec![], missing: BTreeMap::new() } }
    /// Mesh-local bounds, if the mesh exists.
    pub fn bounds(&self, name: &str) -> Option<(Vec3, Vec3)> { self.reg.get(name).map(|i| { let a = self.reg.asset(i); (a.min, a.max) }) }
    pub fn put(&mut self, name: &str, pos: Vec3, rot: Quat, scale: f32, tint: [u8; 3]) { let i = info(name); self.put_info(name, pos, rot, scale, tint, i) }
    pub fn put_info(&mut self, name: &str, pos: Vec3, rot: Quat, scale: f32, tint: [u8; 3], i: Info) {
        let Some(mesh) = dress(name, pos).and_then(|n| self.reg.get(&n)).or_else(|| self.reg.get(name)) else { *self.missing.entry(name.into()).or_default() += 1; return };
        let k = scale.max(0.4); let harvest = i.harvest.map(|h| Harvest { hp: h.hp * k, yield_: (h.yield_ as f32 * k) as u16, ..h });
        self.objs.push(WorldObject { mesh, pos, rot, scale, tint: [tint[0], tint[1], tint[2], 255], harvest, surface: i.surface, solid: i.solid }); }
    pub fn yaw(&mut self, name: &str, pos: Vec3, yaw: f32, tint: [u8; 3]) { self.put(name, pos, Quat::from_rotation_y(yaw), 1.0, tint) }
}
#[cfg(test)]
mod tests { use super::*;
    /// Forty containers in a yard, two high: every number turns up, none of them on more than two in five, and the same place always gets the same one.
    #[test] fn numbers_are_mixed() { for (name, n) in DRESSES { let mut seen = BTreeMap::<Option<String>, usize>::new(); for i in 0..40 { let p = vec3(100.0 + (i % 10) as f32 * 2.75, 6.0 + (i / 20) as f32 * 2.61, -300.0 + (i / 10 % 2) as f32 * 7.0); assert_eq!(dress(name, p), dress(name, p)); *seen.entry(dress(name, p)).or_default() += 1 }
        assert!(seen.len() == *n && seen.values().all(|v| *v <= if *n > 3 { 16 } else { 22 }), "{name}: {seen:?}") } }
}

#[test]
fn regional_destructibility() {
    for name in ["farm/great_mill", "high/storm_window", "south/box_vinegar", "rig/crew", "city/hall_window", "clutter/sand_fort"] {
        let part = info(name);
        assert!(part.solid && part.harvest.is_some_and(|h| h.hp > 0. && h.yield_ > 0), "{name}");
    }
    for name in ["kit/brick/foundation", "nature/cliff_b", "rig/helipad", "south/quay_wall", "city/strongroom_door"] {
        assert!(info(name).harvest.is_none(), "{name}");
    }
}
